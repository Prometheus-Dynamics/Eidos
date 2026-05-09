use proc_macro::{Delimiter, Group, Literal, TokenStream, TokenTree};
use std::str::FromStr;

#[proc_macro]
pub fn eidos_operation_metadata(input: TokenStream) -> TokenStream {
    match OperationMetadata::parse(input) {
        Ok(metadata) => metadata.expand(),
        Err(message) => compile_error(&message),
    }
}

#[derive(Default)]
struct OperationMetadata {
    ty: String,
    name: String,
    lifecycle: String,
    output: String,
    scratch: String,
    formats: Vec<String>,
    owner: String,
    category: String,
    optimizations: Vec<String>,
    constructor: Option<String>,
    default_config: bool,
    builder: bool,
}

impl OperationMetadata {
    fn parse(input: TokenStream) -> Result<Self, String> {
        let mut tokens = input.into_iter().peekable();
        let ty = match tokens.next() {
            Some(TokenTree::Ident(ident)) => ident.to_string(),
            _ => return Err("expected operation type name as first argument".to_string()),
        };
        consume_comma(&mut tokens)?;

        let mut metadata = Self {
            ty,
            ..Self::default()
        };
        while let Some(token) = tokens.next() {
            let key = match token {
                TokenTree::Ident(ident) => ident.to_string(),
                _ => return Err("expected metadata key".to_string()),
            };
            consume_equals(&mut tokens)?;
            match key.as_str() {
                "name" => metadata.name = parse_string_value(&mut tokens)?,
                "lifecycle" => metadata.lifecycle = parse_string_value(&mut tokens)?,
                "output" => metadata.output = parse_string_value(&mut tokens)?,
                "scratch" => metadata.scratch = parse_string_value(&mut tokens)?,
                "formats" => metadata.formats = parse_string_list(&mut tokens)?,
                "owner" => metadata.owner = parse_string_value(&mut tokens)?,
                "category" => metadata.category = parse_string_value(&mut tokens)?,
                "optimizations" => metadata.optimizations = parse_string_list(&mut tokens)?,
                "constructor" => metadata.constructor = Some(parse_string_value(&mut tokens)?),
                "default_config" => metadata.default_config = parse_bool_value(&mut tokens)?,
                "builder" => metadata.builder = parse_bool_value(&mut tokens)?,
                _ => return Err(format!("unsupported metadata key `{key}`")),
            }
            consume_optional_comma(&mut tokens);
        }
        for (field, value) in [
            ("name", &metadata.name),
            ("lifecycle", &metadata.lifecycle),
            ("output", &metadata.output),
            ("scratch", &metadata.scratch),
        ] {
            if value.is_empty() {
                return Err(format!("missing required metadata field `{field}`"));
            }
        }
        if metadata.formats.is_empty() {
            return Err("metadata field `formats` must contain at least one format".to_string());
        }
        validate_lifecycle(&metadata.lifecycle)?;
        validate_formats(&metadata.formats)?;
        if !metadata.owner.is_empty() {
            validate_owner(&metadata.owner)?;
        }
        if !metadata.category.is_empty() {
            validate_category(&metadata.category)?;
        }
        validate_optimizations(&metadata.optimizations)?;
        if let Some(constructor) = &metadata.constructor
            && constructor != "config"
        {
            return Err("only constructor = \"config\" is supported".to_string());
        }
        if metadata.default_config && metadata.constructor.as_deref() != Some("config") {
            return Err("default_config requires constructor = \"config\"".to_string());
        }
        if metadata.builder && metadata.constructor.as_deref() != Some("config") {
            return Err("builder requires constructor = \"config\"".to_string());
        }
        Ok(metadata)
    }

    fn expand(&self) -> TokenStream {
        let formats = self
            .formats
            .iter()
            .map(|format| format!("\"{format}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let optimizations = self
            .optimizations
            .iter()
            .map(|optimization| format!("\"{optimization}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let owner = self.owner.as_str();
        let category = self.category.as_str();
        let constructor = if self.constructor.as_deref() == Some("config") {
            "pub fn new(config: Config) -> Self { Self { config } }"
        } else {
            ""
        };
        let default_config = if self.default_config {
            "impl Default for {ty} {
                fn default() -> Self {
                    Self::new(Config::default())
                }
            }"
            .replace("{ty}", &self.ty)
        } else {
            String::new()
        };
        let builder_ty = format!("{}Builder", self.ty);
        let builder = if self.builder {
            "pub struct {builder_ty} {
                config: Option<Config>,
            }

            impl {builder_ty} {
                pub fn new() -> Self {
                    Self { config: None }
                }

                pub fn config(mut self, config: Config) -> Self {
                    self.config = Some(config);
                    self
                }

                pub fn build(self) -> {ty} {
                    {ty}::new(self.config.unwrap_or_default())
                }
            }

            impl Default for {builder_ty} {
                fn default() -> Self {
                    Self::new()
                }
            }"
            .replace("{builder_ty}", &builder_ty)
            .replace("{ty}", &self.ty)
        } else {
            String::new()
        };
        let expanded = format!(
            "impl {ty} {{
                pub const EIDOS_OPERATION_NAME: &'static str = \"{name}\";
                pub const EIDOS_OPERATION_LIFECYCLE: &'static str = \"{lifecycle}\";
                pub const EIDOS_OPERATION_OUTPUT: &'static str = \"{output}\";
                pub const EIDOS_OPERATION_SCRATCH: &'static str = \"{scratch}\";
                pub const EIDOS_OPERATION_OWNER: &'static str = \"{owner}\";
                pub const EIDOS_OPERATION_CATEGORY: &'static str = \"{category}\";
                pub const EIDOS_OPERATION_FORMATS: &'static [&'static str] = &[{formats}];
                pub const EIDOS_METHOD_FORMAT_SUPPORT: &'static [&'static str] = Self::EIDOS_OPERATION_FORMATS;
                pub const EIDOS_OPERATION_OPTIMIZATIONS: &'static [&'static str] = &[{optimizations}];
                pub const EIDOS_OPERATION_TRACE_LABEL: &'static str = \"{name}\";
                {constructor}
                pub fn supports_format(format: &str) -> bool {{
                    Self::EIDOS_OPERATION_FORMATS.iter().any(|candidate| *candidate == format)
                }}
                pub fn operation_inventory_markdown() -> String {{
                    format!(
                        \"| {{}} | {{}} | {{}} | {{}} | {{}} | {{}} |\\n\",
                        Self::EIDOS_OPERATION_OWNER,
                        Self::EIDOS_OPERATION_CATEGORY,
                        Self::EIDOS_OPERATION_NAME,
                        Self::EIDOS_OPERATION_LIFECYCLE,
                        Self::EIDOS_OPERATION_OUTPUT,
                        Self::EIDOS_OPERATION_FORMATS.join(\", \"),
                    )
                }}
                pub fn format_support_markdown() -> String {{
                    let mut out = String::from(\"| Format | Supported |\\n| --- | --- |\\n\");
                    for format in Self::EIDOS_OPERATION_FORMATS {{
                        out.push_str(&format!(\"| {{}} | yes |\\n\", format));
                    }}
                    out
                }}
                pub fn metadata_docs_match() -> bool {{
                    let inventory = Self::operation_inventory_markdown();
                    let formats = Self::format_support_markdown();
                    inventory.contains(Self::EIDOS_OPERATION_NAME)
                        && inventory.contains(Self::EIDOS_OPERATION_OUTPUT)
                        && Self::EIDOS_OPERATION_FORMATS.iter().all(|format| formats.contains(*format))
                }}
            }}",
            ty = self.ty,
            name = self.name,
            lifecycle = self.lifecycle,
            output = self.output,
            scratch = self.scratch,
            owner = owner,
            category = category,
            formats = formats,
            optimizations = optimizations,
            constructor = constructor,
        );
        let expanded = format!("{expanded}\n{default_config}\n{builder}");
        TokenStream::from_str(&expanded)
            .unwrap_or_else(|_| compile_error("failed to expand Eidos operation metadata"))
    }
}

fn consume_comma<I>(tokens: &mut std::iter::Peekable<I>) -> Result<(), String>
where
    I: Iterator<Item = TokenTree>,
{
    match tokens.next() {
        Some(TokenTree::Punct(punct)) if punct.as_char() == ',' => Ok(()),
        _ => Err("expected comma".to_string()),
    }
}

fn consume_optional_comma<I>(tokens: &mut std::iter::Peekable<I>)
where
    I: Iterator<Item = TokenTree>,
{
    if matches!(tokens.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == ',') {
        tokens.next();
    }
}

fn consume_equals<I>(tokens: &mut std::iter::Peekable<I>) -> Result<(), String>
where
    I: Iterator<Item = TokenTree>,
{
    match tokens.next() {
        Some(TokenTree::Punct(punct)) if punct.as_char() == '=' => Ok(()),
        _ => Err("expected equals sign".to_string()),
    }
}

fn parse_string_value<I>(tokens: &mut std::iter::Peekable<I>) -> Result<String, String>
where
    I: Iterator<Item = TokenTree>,
{
    match tokens.next() {
        Some(TokenTree::Literal(literal)) => literal_to_string(literal),
        _ => Err("expected string literal".to_string()),
    }
}

fn parse_string_list<I>(tokens: &mut std::iter::Peekable<I>) -> Result<Vec<String>, String>
where
    I: Iterator<Item = TokenTree>,
{
    let group = match tokens.next() {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Bracket => group,
        _ => return Err("expected bracketed string literal list".to_string()),
    };
    parse_group_strings(group)
}

fn parse_bool_value<I>(tokens: &mut std::iter::Peekable<I>) -> Result<bool, String>
where
    I: Iterator<Item = TokenTree>,
{
    match tokens.next() {
        Some(TokenTree::Ident(ident)) if ident.to_string() == "true" => Ok(true),
        Some(TokenTree::Ident(ident)) if ident.to_string() == "false" => Ok(false),
        _ => Err("expected boolean literal".to_string()),
    }
}

fn parse_group_strings(group: Group) -> Result<Vec<String>, String> {
    let mut values = Vec::new();
    let mut tokens = group.stream().into_iter().peekable();
    while tokens.peek().is_some() {
        values.push(parse_string_value(&mut tokens)?);
        consume_optional_comma(&mut tokens);
    }
    Ok(values)
}

fn literal_to_string(literal: Literal) -> Result<String, String> {
    let text = literal.to_string();
    text.strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .map(str::to_string)
        .ok_or_else(|| "expected string literal".to_string())
}

fn validate_lifecycle(lifecycle: &str) -> Result<(), String> {
    match lifecycle {
        "dst_required" | "in_place" | "query" => Ok(()),
        _ => Err(format!("unsupported lifecycle metadata `{lifecycle}`")),
    }
}

fn validate_formats(formats: &[String]) -> Result<(), String> {
    for format in formats {
        match format.as_str() {
            "R8" | "GREY" | "RGB" | "BGR" | "BGR3" | "RGBA" | "BGRA" | "NV12" | "YUYV" => {}
            _ => return Err(format!("unsupported format metadata `{format}`")),
        }
    }
    Ok(())
}

fn validate_owner(owner: &str) -> Result<(), String> {
    match owner {
        "eidos-core" | "eidos-frame" | "eidos-scratch" | "eidos-mask" | "eidos-filter"
        | "eidos-sampling" | "eidos-geometry" | "eidos-color" | "eidos-contour" | "eidos-draw"
        | "eidos-motion" | "eidos-calibration" | "eidos-temporal" | "eidos-aruco"
        | "eidos-detectors" | "eidos-io" => Ok(()),
        _ => Err(format!("unsupported owner metadata `{owner}`")),
    }
}

fn validate_category(category: &str) -> Result<(), String> {
    match category {
        "frame" | "sampling" | "threshold" | "morphology" | "components" | "filter"
        | "geometry" | "color" | "contour" | "draw" | "motion" | "calibration" | "temporal"
        | "aruco" | "detector" | "io" => Ok(()),
        _ => Err(format!("unsupported category metadata `{category}`")),
    }
}

fn validate_optimizations(optimizations: &[String]) -> Result<(), String> {
    for optimization in optimizations {
        match optimization.as_str() {
            "algorithmic" | "format-native" | "allocation-free" | "scratch/precompute"
            | "ROI/tiling" | "cache traversal" | "branch/dispatch" | "parallel CPU"
            | "portable SIMD" | "architecture SIMD" | "benchmark proof" => {}
            _ => {
                return Err(format!(
                    "unsupported optimization metadata `{optimization}`"
                ));
            }
        }
    }
    Ok(())
}

fn compile_error(message: &str) -> TokenStream {
    TokenStream::from_str(&format!("compile_error!(\"{}\");", escape(message)))
        .expect("compile_error expansion")
}

fn escape(message: &str) -> String {
    message.replace('\\', "\\\\").replace('"', "\\\"")
}
