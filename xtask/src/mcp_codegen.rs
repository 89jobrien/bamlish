//! Generates runnable metadata, JSON Schemas, and dispatch from BAML sources and clients.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Fields, GenericArgument, Ident, Item, Token, Type, parenthesized};

const MARKDOWN_MAX_LENGTH: usize = 1024 * 1024;
const MARKDOWN_CONTEXT_MAX_LENGTH: usize = 16 * 1024;
const MARKDOWN_PATH_MAX_LENGTH: usize = 4 * 1024;
const MARKDOWN_PATHS_MAX_ITEMS: usize = 10_000;
const MARKDOWN_PATHS_MAX_TOTAL_LENGTH: usize = 2 * 1024 * 1024;

#[derive(Debug)]
struct FunctionDeclaration {
    name: Ident,
    parameters: Punctuated<FunctionParameter, Token![,]>,
    output: Type,
}

#[derive(Debug)]
struct FunctionParameter {
    name: Ident,
    ty: Type,
}

impl Parse for FunctionDeclaration {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        let parameters_input;
        parenthesized!(parameters_input in input);
        let parameters = parameters_input.parse_terminated(FunctionParameter::parse, Token![,])?;
        input.parse::<Token![->]>()?;
        let output_input;
        parenthesized!(output_input in input);
        let _: Type = output_input.parse()?;
        output_input.parse::<Token![,]>()?;
        let output = output_input.parse()?;
        Ok(Self {
            name,
            parameters,
            output,
        })
    }
}

impl Parse for FunctionParameter {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![:]>()?;
        let ty = input.parse()?;
        Ok(Self { name, ty })
    }
}

#[derive(Debug)]
enum TypeDefinition {
    Struct {
        fields: Vec<StructField>,
        dynamic: bool,
    },
    Enum(Vec<String>),
}

#[derive(Debug)]
struct StructField {
    name: String,
    ty: Type,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FunctionClass {
    Fast,
    Smart,
    PdfFast,
    PdfSmart,
}

/// Writes the runnable catalog derived from generated client types and BAML declarations.
pub fn generate(client_root: &Path, baml_root: &Path, destination: &Path) -> Result<()> {
    let functions = parse_functions(&client_root.join("functions/async_client.rs"))?;
    let definitions = parse_type_definitions(client_root)?;
    let classes = parse_function_classes(baml_root)?;
    let generated = render(&functions, &definitions, &classes)?;
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).context("create generated runnable directory")?;
    }
    fs::write(destination, generated).context("write generated runnable catalog")
}

fn parse_function_classes(root: &Path) -> Result<BTreeMap<String, FunctionClass>> {
    let mut files = Vec::new();
    collect_baml_files(root, &mut files)?;
    let mut classes = BTreeMap::new();
    for file in files {
        let source = fs::read_to_string(&file)
            .with_context(|| format!("read BAML source {}", file.display()))?;
        for (name, class) in parse_function_classes_from_source(&source)? {
            if classes.insert(name.clone(), class).is_some() {
                bail!("duplicate BAML function declaration: {name}");
            }
        }
    }
    Ok(classes)
}

fn collect_baml_files(directory: &Path, files: &mut Vec<std::path::PathBuf>) -> Result<()> {
    for entry in fs::read_dir(directory)
        .with_context(|| format!("read BAML directory {}", directory.display()))?
    {
        let path = entry?.path();
        if path.is_dir() {
            collect_baml_files(&path, files)?;
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("baml") {
            files.push(path);
        }
    }
    files.sort();
    Ok(())
}

fn parse_function_classes_from_source(source: &str) -> Result<Vec<(String, FunctionClass)>> {
    let mut pending = None;
    let mut classes = Vec::new();
    let mut in_raw_string = false;
    for line in source.lines() {
        let trimmed = line.trim();
        if in_raw_string {
            if trimmed.contains("\"#") {
                in_raw_string = false;
            }
            continue;
        }
        if let Some(start) = trimmed.find("#\"") {
            in_raw_string = !trimmed[start + 2..].contains("\"#");
            continue;
        }
        if let Some(declaration) = trimmed.strip_prefix("function ") {
            let name = declaration
                .split(['(', ' ', '\t'])
                .next()
                .filter(|name| !name.is_empty())
                .context("BAML function declaration is missing a name")?;
            pending = Some(name.to_string());
            continue;
        }
        let Some(name) = pending.as_ref() else {
            continue;
        };
        let Some(client) = trimmed.strip_prefix("client ") else {
            continue;
        };
        let class = match client.split_whitespace().next() {
            Some("Fast") => FunctionClass::Fast,
            Some("Smart") => FunctionClass::Smart,
            Some("PdfFast") => FunctionClass::PdfFast,
            Some("PdfSmart") => FunctionClass::PdfSmart,
            Some(other) => bail!("function {name} uses unsupported client class {other}"),
            None => bail!("function {name} has an empty client declaration"),
        };
        classes.push((name.clone(), class));
        pending = None;
    }
    if let Some(name) = pending {
        bail!("function {name} is missing a client declaration");
    }
    Ok(classes)
}

fn parse_functions(path: &Path) -> Result<Vec<FunctionDeclaration>> {
    let source = fs::read_to_string(path).context("read generated async client")?;
    let syntax = syn::parse_file(&source).context("parse generated async client")?;
    let mut functions: Vec<FunctionDeclaration> = Vec::new();
    for item in syntax.items {
        let Item::Macro(item_macro) = item else {
            continue;
        };
        if !item_macro.mac.path.is_ident("baml_function_async") {
            continue;
        }
        functions.push(
            syn::parse2(item_macro.mac.tokens).context("parse baml_function_async invocation")?,
        );
    }
    functions.sort_by_key(|function| function.name.to_string());
    if functions.is_empty() {
        bail!("generated async client contains no BAML functions");
    }
    Ok(functions)
}

fn parse_type_definitions(client_root: &Path) -> Result<BTreeMap<String, TypeDefinition>> {
    let mut definitions = BTreeMap::new();
    for relative in ["types/classes.rs", "types/enums.rs", "types/unions.rs"] {
        let unions = relative.ends_with("unions.rs");
        let source = fs::read_to_string(client_root.join(relative))
            .with_context(|| format!("read generated {relative}"))?;
        let syntax = syn::parse_file(&source).with_context(|| format!("parse {relative}"))?;
        for item in syntax.items {
            match item {
                Item::Struct(item) => {
                    let Fields::Named(fields) = item.fields else {
                        continue;
                    };
                    let fields = fields
                        .named
                        .into_iter()
                        .filter_map(|field| {
                            let name = field.ident?.to_string();
                            (name != "__dynamic").then_some(StructField { name, ty: field.ty })
                        })
                        .collect();
                    let dynamic = item.attrs.iter().any(|attr| attr.path().is_ident("baml"));
                    definitions.insert(
                        item.ident.to_string(),
                        TypeDefinition::Struct { fields, dynamic },
                    );
                }
                Item::Enum(item) => {
                    let values = item
                        .variants
                        .into_iter()
                        .filter(|variant| variant.ident != "_Dynamic")
                        .map(|variant| enum_value(&variant.ident.to_string(), unions))
                        .collect();
                    definitions.insert(item.ident.to_string(), TypeDefinition::Enum(values));
                }
                _ => {}
            }
        }
    }
    Ok(definitions)
}

fn enum_value(variant: &str, literal_union: bool) -> String {
    if literal_union {
        variant.strip_prefix('K').unwrap_or(variant).to_string()
    } else {
        variant.to_string()
    }
}

fn render(
    functions: &[FunctionDeclaration],
    definitions: &BTreeMap<String, TypeDefinition>,
    classes: &BTreeMap<String, FunctionClass>,
) -> Result<String> {
    let mut tool_names = BTreeSet::new();
    for function in functions {
        let tool_name = to_snake_case(&function.name.to_string());
        if !tool_names.insert(tool_name.clone()) {
            bail!("duplicate generated MCP tool name: {tool_name}");
        }
    }
    let mut output = String::from(
        "// This file is generated by `cargo xtask generate`. Do not edit.\n\n\
         use serde::Deserialize;\n\
         use serde_json::Value;\n\n\
         use crate::{InvokeError, RunnableClass, RunnableDefinition, RunnableLimits};\n\n",
    );

    if functions.iter().any(function_has_pdf_parameter) {
        output.push_str(
            "#[derive(Debug, Deserialize)]\n\
             #[serde(deny_unknown_fields)]\n\
             struct PdfInput {\n\
                 base64: String,\n\
                 media_type: Option<String>,\n\
             }\n\n\
             impl PdfInput {\n\
                 fn into_pdf(self) -> Result<crate::Pdf, String> {\n\
                     if self.base64.trim().is_empty() {\n\
                         return Err(\"PDF base64 content must not be empty\".to_string());\n\
                     }\n\
                     if self.base64.len() > 64 * 1024 * 1024 {\n\
                         return Err(\"PDF base64 content exceeds the 64 MiB limit\".to_string());\n\
                     }\n\
                     let payload = self\n\
                         .base64\n\
                         .strip_prefix(\"data:application/pdf;base64,\")\n\
                         .unwrap_or(&self.base64);\n\
                     if !payload.starts_with(\"JVBERi0\") {\n\
                         return Err(\"PDF payload must begin with a PDF signature\".to_string());\n\
                     }\n\
                     if !payload.len().is_multiple_of(4)\n\
                         || !payload.bytes().all(|byte| {\n\
                             byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=')\n\
                         })\n\
                     {\n\
                         return Err(\"PDF payload is not valid standard base64\".to_string());\n\
                     }\n\
                     let media_type = self.media_type.as_deref().unwrap_or(\"application/pdf\");\n\
                     if media_type != \"application/pdf\" {\n\
                         return Err(format!(\"unsupported PDF media type: {media_type}\"));\n\
                     }\n\
                     Ok(crate::baml_client::new_pdf_from_base64(\n\
                         payload,\n\
                         Some(media_type),\n\
                     ))\n\
                 }\n\
             }\n\n",
        );
    }

    for function in functions {
        render_input_struct(&mut output, function)?;
    }

    output.push_str("pub(super) static RUNNABLES: &[RunnableDefinition] = &[\n");
    for function in functions {
        let baml_name = function.name.to_string();
        let tool_name = to_snake_case(&baml_name);
        let class = classes
            .get(&baml_name)
            .with_context(|| format!("missing BAML client class for {baml_name}"))?;
        let (class_name, supports_local) = match class {
            FunctionClass::Fast => ("Fast", true),
            FunctionClass::Smart => ("Smart", true),
            FunctionClass::PdfFast => ("Fast", false),
            FunctionClass::PdfSmart => ("Smart", false),
        };
        let max_argument_bytes = runnable_max_argument_bytes(function);
        let (input_schema, output_schema) = schemas_for_function(function, definitions);
        writeln!(
            output,
            "    RunnableDefinition {{\n        name: \"{tool_name}\",\n        baml_name: \"{baml_name}\",\n        description: \"Invoke the {baml_name} BAML function.\",\n        input_schema: r#\"{input_schema}\"#,\n        output_schema: r#\"{output_schema}\"#,\n        class: RunnableClass::{class_name},\n        limits: RunnableLimits::new({max_argument_bytes}),\n        supports_local: {supports_local},\n    }},"
        )?;
    }
    output.push_str("];\n\n");

    output.push_str(
        "pub(super) async fn invoke_generated(\n    name: &str,\n    arguments: Value,\n    client_override: Option<&str>,\n) -> Result<Value, InvokeError> {\n    match name {\n",
    );
    for function in functions {
        render_dispatch_arm(&mut output, function)?;
    }
    output.push_str(
        "        _ => Err(InvokeError::UnknownRunnable { name: name.to_string() }),\n    }\n}\n",
    );
    Ok(output)
}

fn render_input_struct(output: &mut String, function: &FunctionDeclaration) -> Result<()> {
    let input_name = input_type_name(&function.name.to_string());
    writeln!(
        output,
        "#[derive(Debug, Deserialize)]\n#[serde(deny_unknown_fields)]\nstruct {}Input {{",
        input_name
    )?;
    for parameter in &function.parameters {
        if is_markdown_function(function) && parameter.name == "markdown" {
            output.push_str("    markdown: Option<String>,\n");
            output.push_str("    source: Option<crate::MarkdownSource>,\n");
            continue;
        }
        writeln!(
            output,
            "    {}: {},",
            rust_field_name(&parameter.name.to_string()),
            owned_type(&parameter.ty)?
        )?;
    }
    if function.name == "ExtractDynamicData" {
        output.push_str("    baml_schema: String,\n");
    }
    output.push_str("}\n\n");
    Ok(())
}

fn schemas_for_function(
    function: &FunctionDeclaration,
    definitions: &BTreeMap<String, TypeDefinition>,
) -> (Value, Value) {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for parameter in &function.parameters {
        let name = parameter.name.to_string();
        properties.insert(
            name.clone(),
            schema_for_parameter(function, parameter, definitions),
        );
        if !is_option(&parameter.ty) && !(is_markdown_function(function) && name == "markdown") {
            required.push(Value::String(name));
        }
    }
    if is_markdown_function(function) {
        properties.insert("source".into(), markdown_source_schema());
    }
    if function.name == "ExtractDynamicData" {
        properties.insert(
            "baml_schema".into(),
            json!({
                "type": "string",
                "description": "BAML declarations that extend dynamic class DynamicExtraction",
            }),
        );
        required.push(Value::String("baml_schema".into()));
    }
    let mut input_schema = json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    });
    if is_markdown_function(function) {
        input_schema["oneOf"] = json!([
            {
                "required": ["markdown"],
                "properties": {
                    "markdown": { "type": "string" },
                    "source": { "type": "null" }
                }
            },
            {
                "required": ["source"],
                "properties": {
                    "markdown": { "type": "null" },
                    "source": { "not": { "type": "null" } }
                }
            }
        ]);
    }
    let output_schema = schema_for_type(&function.output, definitions, &mut BTreeSet::new());
    (input_schema, output_schema)
}

fn markdown_source_schema() -> Value {
    json!({
        "oneOf": [
            {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "const": "path" },
                    "path": { "type": "string", "maxLength": MARKDOWN_PATH_MAX_LENGTH }
                },
                "required": ["kind", "path"],
                "additionalProperties": false
            },
            {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "const": "url" },
                    "url": { "type": "string", "maxLength": MARKDOWN_PATH_MAX_LENGTH }
                },
                "required": ["kind", "url"],
                "additionalProperties": false
            },
            { "type": "null" }
        ]
    })
}

fn render_dispatch_arm(output: &mut String, function: &FunctionDeclaration) -> Result<()> {
    let baml_name = function.name.to_string();
    let tool_name = to_snake_case(&baml_name);
    let input_name = input_type_name(&baml_name);
    writeln!(output, "        \"{tool_name}\" => {{")?;
    let mutability = if is_markdown_function(function) {
        "mut "
    } else {
        ""
    };
    writeln!(
        output,
        "            let {mutability}input: {input_name}Input = serde_json::from_value(arguments).map_err(|error| InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: error.to_string() }})?;"
    )?;
    for parameter in &function.parameters {
        if is_pdf_type(&parameter.ty) {
            let field = rust_field_name(&parameter.name.to_string());
            writeln!(
                output,
                "            let {field}_pdf = input.{field}.into_pdf().map_err(|message| InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message }})?;"
            )?;
        }
    }
    if is_markdown_function(function) {
        writeln!(
            output,
            "            let loaded_markdown = crate::resolve_markdown_input(input.markdown.take(), input.source.take()).await.map_err(|error| InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: error.to_string() }})?;"
        )?;
        writeln!(
            output,
            "            let client_override = if loaded_markdown.requires_local_provider() {{ Some(crate::runnable(\"{tool_name}\").and_then(|definition| definition.client_for(crate::ProviderMode::Local)).ok_or_else(|| InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"local provider is unavailable for path-loaded Markdown\".to_string() }})?) }} else {{ client_override }};"
        )?;
        if function
            .parameters
            .iter()
            .any(|parameter| parameter.name == "source_path")
        {
            output.push_str(
                "            if input.source_path.is_none() { input.source_path = loaded_markdown.source_label().map(str::to_owned); }\n",
            );
        }
        render_markdown_validation(output, function, &tool_name)?;
    }
    if function.name == "ExtractDynamicData" {
        writeln!(
            output,
            "            let function = crate::B.{baml_name}.with_type_builder(&{{ let builder = crate::TypeBuilder::new(); builder.add_baml(&input.baml_schema).map_err(|error| InvokeError::InvalidArguments {{ runnable: \"extract_dynamic_data\", message: error.to_string() }})?; builder }});"
        )?;
    } else {
        writeln!(
            output,
            "            let function = crate::B.{baml_name}.clone();"
        )?;
    }
    writeln!(
        output,
        "            let function = if let Some(client) = client_override {{ function.with_client(client) }} else {{ function }};"
    )?;
    output.push_str("            let result = function.call(");
    for (index, parameter) in function.parameters.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        let field = rust_field_name(&parameter.name.to_string());
        if is_markdown_function(function) && parameter.name == "markdown" {
            write!(output, "loaded_markdown.content()")?;
        } else if is_pdf_type(&parameter.ty) {
            write!(output, "&{field}_pdf")?;
        } else if matches!(parameter.ty, Type::Reference(_)) {
            write!(output, "&input.{field}")?;
        } else {
            write!(output, "input.{field}")?;
        }
    }
    writeln!(
        output,
        ").await.map_err(|error| InvokeError::Execution {{ runnable: \"{tool_name}\", message: error.to_string() }})?;"
    )?;
    writeln!(
        output,
        "            serde_json::to_value(result).map_err(|error| InvokeError::Serialization {{ runnable: \"{tool_name}\", message: error.to_string() }})"
    )?;
    output.push_str("        }\n");
    Ok(())
}

fn render_markdown_validation(
    output: &mut String,
    function: &FunctionDeclaration,
    tool_name: &str,
) -> Result<()> {
    for parameter in &function.parameters {
        let field = rust_field_name(&parameter.name.to_string());
        match parameter.name.to_string().as_str() {
            "markdown" => {
                writeln!(
                    output,
                    "            if loaded_markdown.content().trim().is_empty() {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown input must not be empty\".to_string() }}); }}"
                )?;
                writeln!(
                    output,
                    "            if loaded_markdown.content().len() > {MARKDOWN_MAX_LENGTH} {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown input exceeds the 1 MiB limit\".to_string() }}); }}"
                )?;
            }
            "source_path" => {
                writeln!(
                    output,
                    "            if input.{field}.as_ref().is_some_and(|value| value.len() > {MARKDOWN_PATH_MAX_LENGTH}) {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown source path exceeds the 4 KiB limit\".to_string() }}); }}"
                )?;
                writeln!(
                    output,
                    "            if input.{field}.as_ref().is_some_and(|value| value.chars().any(char::is_control)) {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown source path contains control characters\".to_string() }}); }}"
                )?;
            }
            "available_paths" => {
                writeln!(
                    output,
                    "            if input.{field}.len() > {MARKDOWN_PATHS_MAX_ITEMS} {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown path inventory exceeds 10000 items\".to_string() }}); }}"
                )?;
                writeln!(
                    output,
                    "            if input.{field}.iter().any(|value| value.len() > {MARKDOWN_PATH_MAX_LENGTH}) {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown path exceeds the 4 KiB limit\".to_string() }}); }}"
                )?;
                writeln!(
                    output,
                    "            if input.{field}.iter().map(String::len).sum::<usize>() > {MARKDOWN_PATHS_MAX_TOTAL_LENGTH} {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown path inventory exceeds the 2 MiB aggregate limit\".to_string() }}); }}"
                )?;
                writeln!(
                    output,
                    "            if input.{field}.iter().any(|value| value.chars().any(char::is_control)) {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown path contains control characters\".to_string() }}); }}"
                )?;
            }
            "question" | "instructions" => {
                writeln!(
                    output,
                    "            if input.{field}.trim().is_empty() {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown request context must not be empty\".to_string() }}); }}"
                )?;
                writeln!(
                    output,
                    "            if input.{field}.len() > {MARKDOWN_CONTEXT_MAX_LENGTH} {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown request context exceeds the 16 KiB limit\".to_string() }}); }}"
                )?;
            }
            "analysis_focus" | "focus" | "intended_audience" => {
                writeln!(
                    output,
                    "            if input.{field}.as_ref().is_some_and(|value| value.len() > {MARKDOWN_CONTEXT_MAX_LENGTH}) {{ return Err(InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: \"Markdown request context exceeds the 16 KiB limit\".to_string() }}); }}"
                )?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn owned_type(ty: &Type) -> Result<String> {
    match ty {
        Type::ImplTrait(_) => Ok("String".into()),
        Type::Reference(reference) => match reference.elem.as_ref() {
            Type::Slice(slice) => Ok(format!("Vec<{}>", owned_type(&slice.elem)?)),
            inner => owned_type(inner),
        },
        Type::Slice(slice) => Ok(format!("Vec<{}>", owned_type(&slice.elem)?)),
        Type::Path(path) => {
            let segment = path
                .path
                .segments
                .last()
                .context("type path has no segment")?;
            let name = segment.ident.to_string();
            if name == "Pdf" {
                return Ok("PdfInput".into());
            }
            if matches!(name.as_str(), "Option" | "Vec") {
                let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
                    bail!("{name} is missing a type argument");
                };
                let inner = arguments
                    .args
                    .iter()
                    .find_map(|argument| match argument {
                        GenericArgument::Type(ty) => Some(ty),
                        _ => None,
                    })
                    .context("container is missing a type argument")?;
                return Ok(format!("{name}<{}>", owned_type(inner)?));
            }
            if matches!(name.as_str(), "String" | "i64" | "f64" | "bool") {
                Ok(name)
            } else {
                Ok(format!("crate::{name}"))
            }
        }
        Type::Paren(paren) => owned_type(&paren.elem),
        Type::Group(group) => owned_type(&group.elem),
        other => bail!("unsupported generated parameter type: {other:?}"),
    }
}

fn schema_for_type(
    ty: &Type,
    definitions: &BTreeMap<String, TypeDefinition>,
    visiting: &mut BTreeSet<String>,
) -> Value {
    match ty {
        Type::ImplTrait(_) => json!({ "type": "string" }),
        Type::Reference(reference) => match reference.elem.as_ref() {
            Type::Slice(slice) => json!({
                "type": "array",
                "items": schema_for_type(&slice.elem, definitions, visiting),
            }),
            inner => schema_for_type(inner, definitions, visiting),
        },
        Type::Slice(slice) => json!({
            "type": "array",
            "items": schema_for_type(&slice.elem, definitions, visiting),
        }),
        Type::Paren(paren) => schema_for_type(&paren.elem, definitions, visiting),
        Type::Group(group) => schema_for_type(&group.elem, definitions, visiting),
        Type::Path(path) => schema_for_path(path, definitions, visiting),
        _ => json!({}),
    }
}

fn schema_for_parameter(
    function: &FunctionDeclaration,
    parameter: &FunctionParameter,
    definitions: &BTreeMap<String, TypeDefinition>,
) -> Value {
    if !is_markdown_function(function) {
        return schema_for_type(&parameter.ty, definitions, &mut BTreeSet::new());
    }

    match parameter.name.to_string().as_str() {
        "markdown" => json!({
            "anyOf": [
                {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": MARKDOWN_MAX_LENGTH
                },
                { "type": "null" }
            ]
        }),
        "source_path" => json!({
            "anyOf": [
                { "type": "string", "maxLength": MARKDOWN_PATH_MAX_LENGTH },
                { "type": "null" }
            ]
        }),
        "available_paths" => json!({
            "type": "array",
            "maxItems": MARKDOWN_PATHS_MAX_ITEMS,
            "description": "Runtime also limits aggregate UTF-8 path bytes to 2 MiB",
            "items": { "type": "string", "maxLength": MARKDOWN_PATH_MAX_LENGTH },
        }),
        "question" | "instructions" => json!({
            "type": "string",
            "minLength": 1,
            "maxLength": MARKDOWN_CONTEXT_MAX_LENGTH,
        }),
        "analysis_focus" | "focus" | "intended_audience" => json!({
            "anyOf": [
                { "type": "string", "maxLength": MARKDOWN_CONTEXT_MAX_LENGTH },
                { "type": "null" }
            ]
        }),
        _ => schema_for_type(&parameter.ty, definitions, &mut BTreeSet::new()),
    }
}

fn schema_for_path(
    path: &syn::TypePath,
    definitions: &BTreeMap<String, TypeDefinition>,
    visiting: &mut BTreeSet<String>,
) -> Value {
    let Some(segment) = path.path.segments.last() else {
        return json!({});
    };
    let name = segment.ident.to_string();
    match name.as_str() {
        "String" => json!({ "type": "string" }),
        "i64" | "u64" | "usize" => json!({ "type": "integer" }),
        "f64" | "f32" => json!({ "type": "number" }),
        "bool" => json!({ "type": "boolean" }),
        "Option" => first_type_argument(segment)
            .map(|inner| {
                json!({
                    "anyOf": [schema_for_type(inner, definitions, visiting), { "type": "null" }]
                })
            })
            .unwrap_or_else(|| json!({})),
        "Vec" => first_type_argument(segment)
            .map(|inner| {
                json!({
                    "type": "array",
                    "items": schema_for_type(inner, definitions, visiting),
                })
            })
            .unwrap_or_else(|| json!({ "type": "array" })),
        _ => schema_for_named_type(&name, definitions, visiting),
    }
}

fn first_type_argument(segment: &syn::PathSegment) -> Option<&Type> {
    let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return None;
    };
    arguments.args.iter().find_map(|argument| match argument {
        GenericArgument::Type(ty) => Some(ty),
        _ => None,
    })
}

fn schema_for_named_type(
    name: &str,
    definitions: &BTreeMap<String, TypeDefinition>,
    visiting: &mut BTreeSet<String>,
) -> Value {
    if name == "Pdf" {
        return json!({
            "type": "object",
            "properties": {
                "base64": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 67108864
                },
                "media_type": { "type": "string", "const": "application/pdf" }
            },
            "required": ["base64"],
            "additionalProperties": false
        });
    }
    if !visiting.insert(name.to_string()) {
        return json!({ "type": "object" });
    }
    let schema = match definitions.get(name) {
        Some(TypeDefinition::Struct { fields, dynamic }) => {
            let mut properties = Map::new();
            let mut required = Vec::new();
            for field in fields {
                properties.insert(
                    field.name.clone(),
                    schema_for_type(&field.ty, definitions, visiting),
                );
                if !is_option(&field.ty) {
                    required.push(Value::String(field.name.clone()));
                }
            }
            json!({
                "type": "object",
                "properties": properties,
                "required": required,
                "additionalProperties": dynamic,
            })
        }
        Some(TypeDefinition::Enum(values)) => json!({ "type": "string", "enum": values }),
        None => json!({}),
    };
    visiting.remove(name);
    schema
}

fn function_has_pdf_parameter(function: &FunctionDeclaration) -> bool {
    function
        .parameters
        .iter()
        .any(|parameter| is_pdf_type(&parameter.ty))
}

fn is_markdown_function(function: &FunctionDeclaration) -> bool {
    function.name.to_string().contains("Markdown")
}

fn runnable_max_argument_bytes(function: &FunctionDeclaration) -> usize {
    if function_has_pdf_parameter(function) {
        65 * 1024 * 1024
    } else if is_markdown_function(function) {
        4 * 1024 * 1024
    } else {
        1024 * 1024
    }
}

fn is_pdf_type(ty: &Type) -> bool {
    match ty {
        Type::Reference(reference) => is_pdf_type(&reference.elem),
        Type::Paren(paren) => is_pdf_type(&paren.elem),
        Type::Group(group) => is_pdf_type(&group.elem),
        Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Pdf"),
        _ => false,
    }
}

fn is_option(ty: &Type) -> bool {
    match ty {
        Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Option"),
        _ => false,
    }
}

fn to_snake_case(name: &str) -> String {
    let mut output = String::new();
    let characters = name.chars().collect::<Vec<_>>();
    let mut previous_was_separator = true;
    for (index, character) in characters.iter().copied().enumerate() {
        if character == '_' || character == '-' {
            if !previous_was_separator {
                output.push('_');
            }
            previous_was_separator = true;
            continue;
        }
        let previous = index
            .checked_sub(1)
            .and_then(|i| characters.get(i))
            .copied();
        let next = characters.get(index + 1).copied();
        let starts_word = character.is_uppercase()
            && !previous_was_separator
            && (previous.is_some_and(|value| value.is_lowercase() || value.is_ascii_digit())
                || previous.is_some_and(char::is_uppercase)
                    && next.is_some_and(char::is_lowercase));
        if starts_word {
            output.push('_');
        }
        output.extend(character.to_lowercase());
        previous_was_separator = false;
    }
    output.trim_matches('_').to_string()
}

fn rust_field_name(name: &str) -> String {
    match name {
        "type" | "match" | "ref" | "self" | "crate" | "super" => format!("r#{name}"),
        _ => name.to_string(),
    }
}

fn input_type_name(baml_name: &str) -> String {
    baml_name.replace('_', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_case_preserves_existing_word_boundaries() {
        assert_eq!(to_snake_case("AnalyzeBranch"), "analyze_branch");
        assert_eq!(
            to_snake_case("AnalyzeBranch_StrictCritic"),
            "analyze_branch_strict_critic"
        );
        assert_eq!(to_snake_case("TriageCIFailure"), "triage_ci_failure");
    }

    #[test]
    fn literal_union_variants_use_their_values() {
        assert_eq!(enum_value("Kconventional", true), "conventional");
        assert_eq!(enum_value("KDEBUG", true), "DEBUG");
        assert_eq!(enum_value("HIGH", false), "HIGH");
    }

    #[test]
    fn pdf_inputs_have_base64_only_media_schema() {
        let schema = schema_for_named_type("Pdf", &BTreeMap::new(), &mut BTreeSet::new());

        assert_eq!(
            schema,
            json!({
                "type": "object",
                "properties": {
                    "base64": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 67108864
                    },
                    "media_type": { "type": "string", "const": "application/pdf" }
                },
                "required": ["base64"],
                "additionalProperties": false
            })
        );
    }

    #[test]
    fn markdown_inputs_have_bounded_schemas() {
        let analyze: FunctionDeclaration = syn::parse_str(
            "AnalyzeMarkdown(markdown: impl AsRef<str> + BamlEncode, source_path: Option<impl AsRef<str> + BamlEncode>, analysis_focus: Option<impl AsRef<str> + BamlEncode>) -> (stream_types::MarkdownAnalysis, types::MarkdownAnalysis)",
        )
        .expect("parse AnalyzeMarkdown declaration");
        let validate: FunctionDeclaration = syn::parse_str(
            "ValidateMarkdownLinks(markdown: impl AsRef<str> + BamlEncode, available_paths: &[impl AsRef<str> + BamlEncode], source_path: Option<impl AsRef<str> + BamlEncode>) -> (stream_types::MarkdownLinkValidation, types::MarkdownLinkValidation)",
        )
        .expect("parse ValidateMarkdownLinks declaration");

        let (analyze_schema, _) = schemas_for_function(&analyze, &BTreeMap::new());
        let (validate_schema, _) = schemas_for_function(&validate, &BTreeMap::new());

        assert_eq!(
            analyze_schema["properties"]["markdown"]["anyOf"][0]["maxLength"],
            1_048_576
        );
        assert_eq!(
            analyze_schema["properties"]["source"]["oneOf"][0]["properties"]["kind"]["const"],
            "path"
        );
        assert_eq!(
            analyze_schema["properties"]["source"]["oneOf"][1]["properties"]["kind"]["const"],
            "url"
        );
        assert_eq!(analyze_schema["oneOf"].as_array().map(Vec::len), Some(2));
        assert_eq!(
            analyze_schema["properties"]["source_path"]["anyOf"][0]["maxLength"],
            4_096
        );
        assert_eq!(
            validate_schema["properties"]["available_paths"]["maxItems"],
            10_000
        );
        assert_eq!(
            validate_schema["properties"]["available_paths"]["items"]["maxLength"],
            4_096
        );
    }

    #[test]
    fn markdown_source_loading_is_documented() {
        let readme = include_str!("../../README.md");
        let schema = include_str!("../../baml_src/extensions/documents/markdown_analysis.baml");

        assert!(readme.contains(r#""source":{"kind":"path","path":"/docs/guide.md"}"#));
        assert!(readme.contains(r#""source":{"kind":"url","url":"https://"#));
        assert!(readme.contains("private-network"));
        assert!(readme.contains("forced onto the matching local provider"));
        assert!(schema.contains("source-aware runnable adapter"));
    }

    #[test]
    fn baml_client_classes_are_parsed() {
        let classes = parse_function_classes_from_source(
            r##"
                function FastThing(input: string) -> string {
                  client Fast
                }
                function SmartThing(input: string) -> string {
                  client Smart
                }
                function PdfThing(input: pdf) -> string {
                  client PdfSmart
                }
                test FixtureText {
                  functions [FastThing]
                  args {
                    input #"
                      function authorizeAccess in src/auth/permissions.ts:20-35
                    "#
                  }
                }
            "##,
        )
        .expect("parse BAML function classes");

        assert_eq!(
            classes,
            vec![
                ("FastThing".to_string(), FunctionClass::Fast),
                ("SmartThing".to_string(), FunctionClass::Smart),
                ("PdfThing".to_string(), FunctionClass::PdfSmart),
            ]
        );
    }
}
