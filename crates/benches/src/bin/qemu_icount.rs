//! Deterministic guest instruction counts of an `op_metrics marked` run
//! under qemu-user, without TCG plugins (the distribution's static
//! qemu-user has none): qemu logs every translation block it translates
//! (`in_asm`, with the block's encoded bytes) and every block it executes
//! (`exec`, with chaining off so no execution is skipped), into a FIFO this
//! tool reads. Instructions are counted per executed block between the
//! guest's `op_metrics_mark_begin` and `op_metrics_mark_end` blocks.
//!
//! ```text
//! qemu_icount [--isa aarch64|riscv64] [--hot N] -- QEMU [QEMU ARGS] GUEST [GUEST ARGS]
//! ```
//!
//! Output (stdout, after the guest's own): `QIC region=R insns=N blocks=B`
//! per region, `QIC diff insns=N blocks=B` (region 2 minus region 1: one
//! iteration), then the hottest blocks of that difference as
//! `QIC hot pc=0x.. insns=K execs=E share=S hex=..`, most instructions
//! first, covering 99.5% of the difference or `--hot` blocks.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, PartialEq)]
enum Isa {
    Aarch64,
    Riscv64,
}

/// Instruction count of a block's encoded bytes.
fn count_insns(isa: Isa, bytes: &[u8]) -> u32 {
    match isa {
        Isa::Aarch64 => (bytes.len() / 4) as u32,
        Isa::Riscv64 => {
            let mut i = 0;
            let mut n = 0;
            while i + 1 < bytes.len() {
                let low = bytes[i] & 3;
                i += if low == 3 { 4 } else { 2 };
                n += 1;
            }
            n
        }
    }
}

fn hex_bytes(text: &str) -> Vec<u8> {
    let t = text.as_bytes();
    let mut out = Vec::with_capacity(t.len() / 2);
    let nib = |c: u8| match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    };
    let mut i = 0;
    while i + 1 < t.len() {
        out.push(nib(t[i]) << 4 | nib(t[i + 1]));
        i += 2;
    }
    out
}

struct Block {
    insns: u32,
    hex: String,
}

fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let split = args
        .iter()
        .position(|a| a == "--")
        .ok_or("usage: qemu_icount [--isa aarch64|riscv64] [--hot N] -- QEMU ARGS...")?;
    let (opts, cmd) = (&args[..split], &args[split + 1..]);
    let opt = |name: &str| {
        opts.iter()
            .position(|a| a == name)
            .and_then(|i| opts.get(i + 1))
            .cloned()
    };
    let isa = match opt("--isa").as_deref() {
        None | Some("aarch64") => Isa::Aarch64,
        Some("riscv64") => Isa::Riscv64,
        Some(other) => return Err(format!("unknown --isa {other}").into()),
    };
    let max_hot: usize = opt("--hot").map_or(Ok(400), |v| v.parse())?;
    let (qemu, rest) = cmd.split_first().ok_or("no qemu command")?;

    let dir = std::env::var("OPM_TMP").unwrap_or_else(|_| ".".into());
    let fifo = format!("{dir}/qemu_icount.{}.fifo", std::process::id());
    let _ = std::fs::remove_file(&fifo);
    if !Command::new("mkfifo").arg(&fifo).status()?.success() {
        return Err("mkfifo failed".into());
    }
    let mut child = Command::new(qemu)
        .args(["-d", "nochain,exec,in_asm", "-D", &fifo])
        .args(rest)
        .stdout(Stdio::piped())
        .spawn()?;
    let guest_out = child.stdout.take().ok_or("no guest stdout")?;
    let echo = std::thread::spawn(move || {
        let mut text = String::new();
        for line in BufReader::new(guest_out).lines().map_while(Result::ok) {
            text.push_str(&line);
            text.push('\n');
        }
        text
    });
    let opened = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let watcher = unblock_open_if_child_exits(child.id(), fifo.clone(), opened.clone());
    let log = std::fs::File::open(&fifo);
    opened.store(true, std::sync::atomic::Ordering::Release);
    let _ = watcher.join();
    let log = log?;
    let _ = std::fs::remove_file(&fifo);
    grow_pipe(&log);

    let mut state = Parser {
        isa,
        blocks: HashMap::new(),
        execs: [HashMap::new(), HashMap::new(), HashMap::new()],
        totals: [(0, 0); 3],
        region: 0,
        regions_seen: 0,
        pending: None,
    };
    // qemu writes (and flushes) one line at a time; reading whenever a line
    // is there would cost a wakeup per line. Read big chunks, and let the
    // pipe fill for a moment after a short read.
    let mut log = log;
    let mut buf = vec![0u8; 1 << 20];
    let mut have = 0usize;
    loop {
        let n = std::io::Read::read(&mut log, &mut buf[have..])?;
        if n == 0 {
            break;
        }
        have += n;
        let mut start = 0;
        while let Some(end) = buf[start..have].iter().position(|&b| b == b'\n') {
            state.line(&buf[start..start + end]);
            start += end + 1;
        }
        buf.copy_within(start..have, 0);
        have -= start;
        if have == buf.len() {
            buf.resize(buf.len() * 2, 0);
        }
        if n < (1 << 18) {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    if have > 0 {
        state.line(&buf[..have]);
    }
    state.flush();
    let Parser {
        blocks,
        execs,
        totals,
        regions_seen,
        ..
    } = state;
    let status = child.wait()?;
    let guest = echo.join().map_err(|_| "guest output thread")?;
    let mut out = std::io::stdout().lock();
    write!(out, "{guest}")?;
    if !status.success() {
        return Err(format!("guest exited with {status}").into());
    }
    if regions_seen != 2 {
        return Err(format!("expected 2 marked regions, saw {regions_seen}").into());
    }
    for r in 1..=2 {
        writeln!(
            out,
            "QIC region={r} insns={} blocks={}",
            totals[r].0, totals[r].1
        )?;
    }
    let diff_insns = totals[2].0 as i64 - totals[1].0 as i64;
    let diff_blocks = totals[2].1 as i64 - totals[1].1 as i64;
    writeln!(out, "QIC diff insns={diff_insns} blocks={diff_blocks}")?;
    let mut hot: Vec<(u64, i64, u32)> = execs[2]
        .iter()
        .map(|(pc, n)| {
            let base = execs[1].get(pc).copied().unwrap_or(0);
            let insns = blocks.get(pc).map_or(0, |b| b.insns);
            (*pc, *n as i64 - base as i64, insns)
        })
        .filter(|(_, d, _)| *d > 0)
        .collect();
    hot.sort_by_key(|(pc, d, k)| (std::cmp::Reverse(d * i64::from(*k)), *pc));
    let mut covered = 0i64;
    for (pc, d, k) in hot.into_iter().take(max_hot) {
        let work = d * i64::from(k);
        covered += work;
        let hex = blocks.get(&pc).map_or("", |b| b.hex.as_str());
        writeln!(
            out,
            "QIC hot pc={pc:#x} insns={k} execs={d} share={:.5} hex={hex}",
            work as f64 / diff_insns.max(1) as f64
        )?;
        if covered as f64 >= 0.995 * diff_insns.max(1) as f64 {
            break;
        }
    }
    Ok(())
}

struct Parser {
    isa: Isa,
    blocks: HashMap<u64, Block>,
    // Per region: executions of each block pc.
    execs: [HashMap<u64, u64>; 3],
    totals: [(u64, u64); 3],
    region: usize,
    regions_seen: usize,
    /// The block being read: its pc, its encoded bytes as hex (or, where
    /// qemu disassembles, one instruction word per line), and that
    /// per-line instruction count.
    pending: Option<(u64, String, u32)>,
}

fn find(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

fn hex_u64(text: &[u8]) -> Option<u64> {
    std::str::from_utf8(text)
        .ok()
        .and_then(|t| u64::from_str_radix(t, 16).ok())
}

impl Parser {
    fn line(&mut self, l: &[u8]) {
        if let Some(rest) = l.strip_prefix(b"Trace ") {
            if self.pending.is_some() {
                self.flush();
            }
            // Trace 0: 0xHOST [CSBASE/PC/FLAGS/CFLAGS] symbol
            let Some(open) = rest.iter().position(|&b| b == b'[') else {
                return;
            };
            let inner = &rest[open + 1..];
            let mut parts = inner.split(|&b| b == b'/');
            let _ = parts.next();
            let Some(pc) = parts.next().and_then(hex_u64) else {
                return;
            };
            let close = inner.iter().position(|&b| b == b']').unwrap_or(inner.len());
            let symbol = inner.get(close + 1..).unwrap_or(&[]);
            if symbol.len() > 1 && find(symbol, b"op_metrics_mark_") {
                if find(symbol, b"op_metrics_mark_begin") {
                    self.regions_seen += 1;
                    self.region = self.regions_seen.min(2);
                    return;
                }
                if find(symbol, b"op_metrics_mark_end") {
                    self.region = 0;
                    return;
                }
            }
            if self.region > 0 {
                let insns = self.blocks.get(&pc).map_or(0, |b| b.insns);
                let r = self.region;
                self.totals[r].0 += u64::from(insns);
                self.totals[r].1 += 1;
                *self.execs[r].entry(pc).or_insert(0) += 1;
            }
        } else if l.starts_with(b"IN:") {
            self.flush();
            self.pending = Some((u64::MAX, String::new(), 0));
        } else if let Some(hex) = l.strip_prefix(b"OBJD-T: ") {
            if let Some((_, h, _)) = self.pending.as_mut() {
                h.push_str(std::str::from_utf8(hex).unwrap_or("").trim());
            }
        } else if l.starts_with(b"0x") && l.contains(&b':') {
            if let Some((pc, hex, count)) = self.pending.as_mut() {
                let addr = &l[2..];
                let end = addr.iter().position(|&b| b == b':').unwrap_or(addr.len());
                if *pc == u64::MAX {
                    *pc = hex_u64(&addr[..end]).unwrap_or(u64::MAX);
                }
                // `0xADDR:  WORD  mnemonic ...`: a disassembled instruction
                // (riscv); `0xADDR:` alone starts raw bytes (aarch64).
                let rest = addr.get(end + 1..).unwrap_or(&[]);
                if let Some(word) = std::str::from_utf8(rest)
                    .ok()
                    .and_then(|t| t.split_whitespace().next())
                {
                    *count += 1;
                    if !hex.is_empty() {
                        hex.push(' ');
                    }
                    hex.push_str(word);
                }
            }
        } else if l.is_empty() {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if let Some((pc, hex, count)) = self.pending.take()
            && pc != u64::MAX
        {
            let insns = if count > 0 {
                count
            } else {
                count_insns(self.isa, &hex_bytes(&hex))
            };
            self.blocks.insert(pc, Block { insns, hex });
        }
    }
}

/// Opening the trace FIFO for reading waits for qemu to open it for writing. A
/// qemu that exits first (bad arguments, a missing guest, a kill) never does,
/// and the open would wait forever. This thread watches the child without
/// reaping it and, once it has exited while the open still waits, opens the
/// write end itself so the open returns; the reader then sees end of file and
/// the caller reports the child's exit status.
#[allow(unsafe_code)]
fn unblock_open_if_child_exits(
    pid: u32,
    fifo: String,
    opened: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> std::thread::JoinHandle<()> {
    use std::os::unix::fs::OpenOptionsExt;
    std::thread::spawn(move || {
        while !opened.load(std::sync::atomic::Ordering::Acquire) {
            // SAFETY: `waitid` writes only into `info`, a zeroed `siginfo_t`
            // this frame owns; with `WNOWAIT` it reports the child's state
            // without reaping it, so `Child::wait` still collects the status.
            let exited = unsafe {
                let mut info: libc::siginfo_t = std::mem::zeroed();
                libc::waitid(
                    libc::P_PID,
                    pid as libc::id_t,
                    &mut info,
                    libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
                ) == 0
                    && info.si_pid() != 0
            };
            // A non-blocking open of the write end succeeds once the reader
            // waits in its open; before that it fails, and the loop retries.
            if exited
                && std::fs::OpenOptions::new()
                    .write(true)
                    .custom_flags(libc::O_NONBLOCK)
                    .open(&fifo)
                    .is_ok()
            {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    })
}

/// Raises the FIFO's buffer to 1 MiB (the unprivileged maximum), so qemu's
/// line-at-a-time writes do not wake this reader each time.
#[allow(unsafe_code)]
fn grow_pipe(file: &std::fs::File) {
    use std::os::fd::AsRawFd;
    // SAFETY: `fcntl(F_SETPIPE_SZ)` on an open descriptor this function
    // borrows; it only resizes the pipe's buffer (failure is harmless).
    unsafe {
        libc::fcntl(file.as_raw_fd(), libc::F_SETPIPE_SZ, 1 << 20);
    }
}
