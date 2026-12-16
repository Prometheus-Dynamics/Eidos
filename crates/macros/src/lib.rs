//! Derives for the Eidos operation catalog (`eidos_core::catalog`).
//!
//! - `#[derive(OpParams)]` on an op's config struct: the parameter schema
//!   (`OpParams::PARAMS`) from its fields, their doc comments and their
//!   `#[param(...)]` attributes, and `OpParams::from_params`.
//! - `#[derive(ParamEnum)]` on a config enum of unit variants: its variant
//!   names and summaries, and conversions from a variant index.
//!
//! `eidos_core::catalog` re-exports both, and documents the attributes. The
//! expansion names `::eidos_core`, so it works in any crate depending on
//! `eidos-core`. Written against `proc_macro` alone, without `syn`.

use proc_macro::{Delimiter, Group, Literal, Span, TokenStream, TokenTree};
use std::str::FromStr;

#[proc_macro_derive(OpParams, attributes(param, params))]
pub fn derive_op_params(input: TokenStream) -> TokenStream {
    match parse_item(input).and_then(|item| expand_params(&item)) {
        Ok(expanded) => expanded,
        Err(message) => compile_error(&message),
    }
}

#[proc_macro_derive(ParamEnum, attributes(param))]
pub fn derive_param_enum(input: TokenStream) -> TokenStream {
    match parse_item(input).and_then(|item| expand_enum(&item)) {
        Ok(expanded) => expanded,
        Err(message) => compile_error(&message),
    }
}

/// A struct or enum: its name, its own attributes and its members (fields
/// or variants).
struct Item {
    is_enum: bool,
    name: String,
    attrs: Vec<Attr>,
    members: Vec<Member>,
}

/// A field or variant.
struct Member {
    name: String,
    /// The field type's tokens (empty for a variant).
    ty: Vec<TokenTree>,
    attrs: Vec<Attr>,
    /// A variant with fields.
    has_fields: bool,
}

/// An outer attribute: its name and argument tokens (`doc = "..."` keeps
/// the string, `param(...)` its group contents).
enum Attr {
    Doc(String),
    Param(Vec<TokenTree>),
    Params(Vec<TokenTree>),
    Other,
}

fn parse_item(input: TokenStream) -> Result<Item, String> {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    let mut index = 0;
    let attrs = parse_attrs(&tokens, &mut index)?;
    skip_visibility(&tokens, &mut index);
    let is_enum = match tokens.get(index) {
        Some(TokenTree::Ident(ident)) if ident.to_string() == "struct" => false,
        Some(TokenTree::Ident(ident)) if ident.to_string() == "enum" => true,
        _ => return Err("expected a struct or an enum".into()),
    };
    index += 1;
    let name = match tokens.get(index) {
        Some(TokenTree::Ident(ident)) => ident.to_string(),
        _ => return Err("expected a type name".into()),
    };
    index += 1;
    if matches!(tokens.get(index), Some(TokenTree::Punct(punct)) if punct.as_char() == '<') {
        return Err("generic types are not supported".into());
    }
    let body = match tokens.get(index) {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => group,
        _ => return Err("expected named fields or variants in braces".into()),
    };
    let members = split_top_level(body.stream())
        .into_iter()
        .filter(|member| !member.is_empty())
        .map(|member| parse_member(&member, is_enum))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Item {
        is_enum,
        name,
        attrs,
        members,
    })
}

fn parse_member(tokens: &[TokenTree], is_enum: bool) -> Result<Member, String> {
    let mut index = 0;
    let attrs = parse_attrs(tokens, &mut index)?;
    skip_visibility(tokens, &mut index);
    let name = match tokens.get(index) {
        Some(TokenTree::Ident(ident)) => ident.to_string(),
        _ => return Err("expected a field or variant name".into()),
    };
    index += 1;
    if is_enum {
        let has_fields = matches!(tokens.get(index), Some(TokenTree::Group(_)));
        return Ok(Member {
            name,
            ty: Vec::new(),
            attrs,
            has_fields,
        });
    }
    match tokens.get(index) {
        Some(TokenTree::Punct(punct)) if punct.as_char() == ':' => index += 1,
        _ => return Err(format!("expected `:` after field `{name}`")),
    }
    Ok(Member {
        name,
        ty: tokens[index..].to_vec(),
        attrs,
        has_fields: false,
    })
}

fn parse_attrs(tokens: &[TokenTree], index: &mut usize) -> Result<Vec<Attr>, String> {
    let mut attrs = Vec::new();
    while let Some(TokenTree::Punct(punct)) = tokens.get(*index) {
        if punct.as_char() != '#' {
            break;
        }
        let Some(TokenTree::Group(group)) = tokens.get(*index + 1) else {
            return Err("expected an attribute after `#`".into());
        };
        *index += 2;
        let inner: Vec<TokenTree> = group.stream().into_iter().collect();
        let attr = match inner.first() {
            Some(TokenTree::Ident(ident)) if ident.to_string() == "doc" => match inner.get(2) {
                Some(TokenTree::Literal(literal)) => Attr::Doc(unquote(literal)?),
                _ => Attr::Other,
            },
            Some(TokenTree::Ident(ident)) if ident.to_string() == "param" => {
                Attr::Param(group_contents(inner.get(1))?)
            }
            Some(TokenTree::Ident(ident)) if ident.to_string() == "params" => {
                Attr::Params(group_contents(inner.get(1))?)
            }
            _ => Attr::Other,
        };
        attrs.push(attr);
    }
    Ok(attrs)
}

fn group_contents(token: Option<&TokenTree>) -> Result<Vec<TokenTree>, String> {
    match token {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => {
            Ok(group.stream().into_iter().collect())
        }
        _ => Err("expected `param(...)`".into()),
    }
}

fn skip_visibility(tokens: &[TokenTree], index: &mut usize) {
    if matches!(tokens.get(*index), Some(TokenTree::Ident(ident)) if ident.to_string() == "pub") {
        *index += 1;
        if matches!(tokens.get(*index), Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis)
        {
            *index += 1;
        }
    }
}

/// Splits `stream` at commas outside angle brackets.
fn split_top_level(stream: TokenStream) -> Vec<Vec<TokenTree>> {
    let mut parts = vec![Vec::new()];
    let mut depth = 0i32;
    for token in stream {
        if let TokenTree::Punct(punct) = &token {
            match punct.as_char() {
                '<' => depth += 1,
                '>' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(Vec::new());
                    continue;
                }
                _ => {}
            }
        }
        if let Some(part) = parts.last_mut() {
            part.push(token);
        }
    }
    parts
}

/// The text of a string literal (plain or raw), with the common escapes
/// resolved.
fn unquote(literal: &Literal) -> Result<String, String> {
    let text = literal.to_string();
    if let Some(raw) = text.strip_prefix('r') {
        let hashes = raw.len() - raw.trim_start_matches('#').len();
        let inner = &raw[hashes..raw.len() - hashes];
        return inner
            .strip_prefix('"')
            .and_then(|inner| inner.strip_suffix('"'))
            .map(str::to_owned)
            .ok_or_else(|| "expected a string literal".into());
    }
    let inner = text
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .ok_or("expected a string literal")?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some('\'') => out.push('\''),
            Some('0') => out.push('\0'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    Ok(out)
}

/// The doc comment of a member as one line: paragraphs joined, whitespace
/// collapsed.
fn summary(attrs: &[Attr]) -> String {
    let text: Vec<&str> = attrs
        .iter()
        .filter_map(|attr| match attr {
            Attr::Doc(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    text.join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `#[param(...)]` arguments of a member.
#[derive(Default)]
struct ParamArgs {
    default: Option<Vec<TokenTree>>,
    skip: Option<Vec<TokenTree>>,
    range: Option<(Vec<TokenTree>, Vec<TokenTree>)>,
    name: Option<String>,
    label: Option<String>,
    unit: Option<String>,
    flatten: bool,
}

fn param_args(attrs: &[Attr], member: &str) -> Result<ParamArgs, String> {
    let mut args = ParamArgs::default();
    for attr in attrs {
        let Attr::Param(tokens) = attr else { continue };
        for part in split_top_level(tokens.iter().cloned().collect()) {
            if part.is_empty() {
                continue;
            }
            let key = match part.first() {
                Some(TokenTree::Ident(ident)) => ident.to_string(),
                _ => return Err(format!("`{member}`: expected a `param` argument name")),
            };
            if key == "flatten" && part.len() == 1 {
                args.flatten = true;
                continue;
            }
            let value = || -> Result<Vec<TokenTree>, String> {
                match part.get(1) {
                    Some(TokenTree::Punct(punct)) if punct.as_char() == '=' && part.len() > 2 => {
                        Ok(part[2..].to_vec())
                    }
                    _ => Err(format!("`{member}`: expected `{key} = ...`")),
                }
            };
            match key.as_str() {
                "default" => args.default = Some(value()?),
                "skip" => args.skip = Some(value()?),
                "name" | "label" | "unit" => match value()?.as_slice() {
                    [TokenTree::Literal(literal)] => {
                        let text = Some(unquote(literal)?);
                        match key.as_str() {
                            "name" => args.name = text,
                            "label" => args.label = text,
                            _ => args.unit = text,
                        }
                    }
                    _ => return Err(format!("`{member}`: `{key}` takes a string literal")),
                },
                "range" => {
                    let bounds = match part.get(1) {
                        Some(TokenTree::Group(group))
                            if group.delimiter() == Delimiter::Parenthesis =>
                        {
                            split_top_level(group.stream())
                        }
                        _ => return Err(format!("`{member}`: expected `range(min, max)`")),
                    };
                    match <[Vec<TokenTree>; 2]>::try_from(bounds) {
                        Ok([min, max]) if !min.is_empty() && !max.is_empty() => {
                            args.range = Some((min, max));
                        }
                        _ => return Err(format!("`{member}`: expected `range(min, max)`")),
                    }
                }
                other => return Err(format!("`{member}`: unknown `param` argument `{other}`")),
            }
        }
    }
    Ok(args)
}

/// How a field type maps to a parameter kind.
enum FieldClass {
    Bool,
    Int,
    Float,
    /// Any other type: a `ParamEnum`.
    Enum,
}

fn field_class(ty: &[TokenTree]) -> FieldClass {
    match ty {
        [TokenTree::Ident(ident)] => match ident.to_string().as_str() {
            "bool" => FieldClass::Bool,
            "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" => {
                FieldClass::Int
            }
            "f32" | "f64" => FieldClass::Float,
            _ => FieldClass::Enum,
        },
        _ => FieldClass::Enum,
    }
}

fn tokens_to_string(tokens: &[TokenTree]) -> String {
    tokens.iter().cloned().collect::<TokenStream>().to_string()
}

fn string_literal(text: &str) -> String {
    Literal::string(text).to_string()
}

/// An editor's name for a parameter: first letter capitalised, `_` as
/// spaces (`max_points` is "Max points").
fn label_of(name: &str) -> String {
    let spaced = name.replace('_', " ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => spaced,
    }
}

fn snake_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    let chars: Vec<char> = name.chars().collect();
    for (index, c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let after_lower = index > 0 && chars[index - 1].is_ascii_lowercase();
            let before_lower = chars
                .get(index + 1)
                .is_some_and(|next| next.is_ascii_lowercase());
            let after_upper = index > 0 && chars[index - 1].is_ascii_uppercase();
            if index > 0 && (after_lower || (after_upper && before_lower)) {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(*c);
        }
    }
    out
}

const CATALOG: &str = "::eidos_core::catalog";

fn expand_params(item: &Item) -> Result<TokenStream, String> {
    if item.is_enum {
        return Err("`OpParams` derives on a struct; use `ParamEnum` for an enum".into());
    }
    let mut derive_default = false;
    for attr in &item.attrs {
        if let Attr::Params(tokens) = attr {
            match tokens.as_slice() {
                [TokenTree::Ident(ident)] if ident.to_string() == "default" => {
                    derive_default = true;
                }
                _ => return Err("expected `#[params(default)]`".into()),
            }
        }
    }
    // The parameter list is built in a const block: one statement per
    // parameter, or a loop copying a flattened field's parameters. `index`
    // is the const expression of the next parameter's position.
    let mut pushes = Vec::new();
    let mut fields = Vec::new();
    let mut index = String::from("0");
    for member in &item.members {
        let args = param_args(&member.attrs, &member.name)?;
        let ty = tokens_to_string(&member.ty);
        if let Some(skip) = &args.skip {
            fields.push(format!("{}: {},", member.name, tokens_to_string(skip)));
            continue;
        }
        if args.flatten {
            if args.default.is_some() || args.range.is_some() || args.name.is_some() {
                return Err(format!(
                    "field `{}`: `flatten` takes no other `param` argument",
                    member.name
                ));
            }
            let nested = format!("<{ty} as {CATALOG}::OpParams>::PARAMS");
            pushes.push(format!(
                "{{
                    let nested = {nested};
                    let mut i = 0;
                    while i < nested.len() {{
                        out[at] = nested[i];
                        at += 1;
                        i += 1;
                    }}
                }}"
            ));
            fields.push(format!(
                "{}: <{ty} as {CATALOG}::OpParams>::from_params(values.get({index}..).unwrap_or(&[])),",
                member.name
            ));
            index = format!("{index} + {nested}.len()");
            continue;
        }
        let Some(default) = &args.default else {
            return Err(format!(
                "field `{}` needs `#[param(default = ...)]` (or `skip` or `flatten`)",
                member.name
            ));
        };
        let default = tokens_to_string(default);
        let class = field_class(&member.ty);
        let default_value = match class {
            FieldClass::Bool => format!("{CATALOG}::ParamValue::Bool({default})"),
            FieldClass::Int => format!("{CATALOG}::ParamValue::Int(({default}) as i64)"),
            FieldClass::Float => format!("{CATALOG}::ParamValue::Float(({default}) as f64)"),
            FieldClass::Enum => format!("{CATALOG}::ParamValue::Enum(({default}).param_index())"),
        };
        let kind = match (&class, &args.range) {
            (FieldClass::Int, Some((min, max))) => format!(
                "{CATALOG}::ParamKind::Int {{ min: ({}) as i64, max: ({}) as i64 }}",
                tokens_to_string(min),
                tokens_to_string(max)
            ),
            (FieldClass::Float, Some((min, max))) => format!(
                "{CATALOG}::ParamKind::Float {{ min: ({}) as f64, max: ({}) as f64 }}",
                tokens_to_string(min),
                tokens_to_string(max)
            ),
            (_, Some(_)) => {
                return Err(format!(
                    "field `{}`: `range` needs a number type",
                    member.name
                ));
            }
            (_, None) => format!("<{ty} as {CATALOG}::ParamField>::KIND"),
        };
        let name = args.name.clone().unwrap_or_else(|| member.name.clone());
        pushes.push(format!(
            "out[at] = {CATALOG}::ParamSpec {{ name: {}, summary: {}, label: {}, unit: {}, kind: {kind}, default: {default_value} }};
            at += 1;",
            string_literal(&name),
            string_literal(&summary(&member.attrs)),
            string_literal(&args.label.clone().unwrap_or_else(|| label_of(&name))),
            string_literal(args.unit.as_deref().unwrap_or("")),
        ));
        fields.push(format!(
            "{}: {CATALOG}::params::param_field::<{ty}>(values, {index}, &<Self as {CATALOG}::OpParams>::PARAMS[{index}]),",
            member.name
        ));
        index = format!("{index} + 1");
    }
    let name = &item.name;
    let default_impl = if derive_default {
        format!(
            "impl ::core::default::Default for {name} {{
                fn default() -> Self {{
                    <Self as {CATALOG}::OpParams>::from_params(&[])
                }}
            }}"
        )
    } else {
        String::new()
    };
    let expanded = format!(
        "impl {CATALOG}::OpParams for {name} {{
            const PARAMS: &'static [{CATALOG}::ParamSpec] = &{{
                let mut out = [{CATALOG}::params::PLACEHOLDER; {index}];
                #[allow(unused_mut, unused_variables)]
                let mut at = 0usize;
                {pushes}
                out
            }};

            #[allow(unused_variables)]
            fn from_params(values: &[{CATALOG}::ParamValue]) -> Self {{
                Self {{ {fields} }}
            }}
        }}
        {default_impl}",
        pushes = pushes.join("\n"),
        fields = fields.join("\n"),
    );
    parse(&expanded)
}

fn expand_enum(item: &Item) -> Result<TokenStream, String> {
    if !item.is_enum {
        return Err("`ParamEnum` derives on an enum of unit variants".into());
    }
    if item.members.is_empty() {
        return Err("`ParamEnum` needs at least one variant".into());
    }
    if item.members.len() > usize::from(u16::MAX) {
        return Err("too many variants".into());
    }
    let mut variants = Vec::new();
    let mut to_index = Vec::new();
    let mut from_index = Vec::new();
    for (index, member) in item.members.iter().enumerate() {
        if member.has_fields {
            return Err(format!("variant `{}` has fields", member.name));
        }
        let args = param_args(&member.attrs, &member.name)?;
        if args.default.is_some() || args.range.is_some() || args.skip.is_some() || args.flatten {
            return Err(format!("variant `{}`: only `name` applies", member.name));
        }
        let name = args.name.unwrap_or_else(|| snake_case(&member.name));
        variants.push(format!(
            "{CATALOG}::ParamVariant {{ name: {}, summary: {} }},",
            string_literal(&name),
            string_literal(&summary(&member.attrs)),
        ));
        to_index.push(format!("Self::{} => {index},", member.name));
        from_index.push(format!("{index} => Some(Self::{}),", member.name));
    }
    let name = &item.name;
    let expanded = format!(
        "impl {name} {{
            /// Index of this variant in its parameter's variant list.
            pub const fn param_index(self) -> u16 {{
                match self {{ {to_index} }}
            }}
        }}

        impl {CATALOG}::ParamEnum for {name} {{
            const VARIANTS: &'static [{CATALOG}::ParamVariant] = &[{variants}];

            fn from_index(index: u16) -> ::core::option::Option<Self> {{
                match index {{
                    {from_index}
                    _ => ::core::option::Option::None,
                }}
            }}
        }}

        impl {CATALOG}::ParamField for {name} {{
            const KIND: {CATALOG}::ParamKind =
                {CATALOG}::ParamKind::Enum(<Self as {CATALOG}::ParamEnum>::VARIANTS);

            fn from_param(value: {CATALOG}::ParamValue) -> ::core::option::Option<Self> {{
                {CATALOG}::params::enum_from_param(value)
            }}
        }}",
        to_index = to_index.join("\n"),
        variants = variants.join("\n"),
        from_index = from_index.join("\n"),
    );
    parse(&expanded)
}

fn parse(source: &str) -> Result<TokenStream, String> {
    TokenStream::from_str(source).map_err(|error| format!("expansion failed to parse: {error}"))
}

fn compile_error(message: &str) -> TokenStream {
    let mut error = TokenStream::from_str("::core::compile_error!").expect("compile_error path");
    let message: TokenStream = TokenTree::Literal(Literal::string(message)).into();
    let mut group = Group::new(Delimiter::Parenthesis, message);
    group.set_span(Span::call_site());
    error.extend([TokenTree::Group(group)]);
    error.extend(TokenStream::from_str(";"));
    error
}
