/* measure CPU CMD [ARGS...]: runs CMD pinned to CPU (sched_setaffinity, inherited by the
 * child), waits for it (wait4), and appends one line to its standard output:
 *   measure cpu=N rc=R wall_s=W user_s=U sys_s=S cpu_pct=P maxrss_kib=K
 * cpu_pct is (user + sys) / wall, so 100 is one core busy for the whole run. maxrss_kib is
 * the child's peak resident set (ru_maxrss). Part of benches/napa-compare; plain C, no deps. */
#define _GNU_SOURCE
#include <sched.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/time.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static double secs(struct timeval tv) { return (double)tv.tv_sec + (double)tv.tv_usec / 1e6; }

int main(int argc, char **argv) {
    if (argc < 3) { fprintf(stderr, "usage: %s CPU CMD [ARGS...]\n", argv[0]); return 2; }
    const int cpu = atoi(argv[1]);
    cpu_set_t set;
    CPU_ZERO(&set);
    CPU_SET(cpu, &set);
    if (sched_setaffinity(0, sizeof set, &set) != 0) { perror("sched_setaffinity"); return 2; }
    struct timespec t0, t1;
    clock_gettime(CLOCK_MONOTONIC, &t0);
    pid_t pid = fork();
    if (pid < 0) { perror("fork"); return 2; }
    if (pid == 0) { execv(argv[2], argv + 2); perror("execv"); _exit(127); }
    int status = 0;
    struct rusage ru;
    if (wait4(pid, &status, 0, &ru) < 0) { perror("wait4"); return 2; }
    clock_gettime(CLOCK_MONOTONIC, &t1);
    const double wall = (double)(t1.tv_sec - t0.tv_sec) + (double)(t1.tv_nsec - t0.tv_nsec) / 1e9;
    const double user = secs(ru.ru_utime), sys = secs(ru.ru_stime);
    const int rc = WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
    fflush(stdout);
    printf("measure cpu=%d rc=%d wall_s=%.3f user_s=%.3f sys_s=%.3f cpu_pct=%.1f maxrss_kib=%ld\n", cpu, rc,
           wall, user, sys, wall > 0 ? 100.0 * (user + sys) / wall : 0.0, ru.ru_maxrss);
    return rc;
}
