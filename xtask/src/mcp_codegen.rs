use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Fields, GenericArgument, Ident, Item, Token, Type, parenthesized};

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

pub fn generate(client_root: &Path, destination: &Path) -> Result<()> {
    let functions = parse_functions(&client_root.join("functions/async_client.rs"))?;
    let definitions = parse_type_definitions(client_root)?;
    let generated = render(&functions, &definitions)?;
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).context("create generated runnable directory")?;
    }
    fs::write(destination, generated).context("write generated runnable catalog")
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
         use crate::{InvokeError, RunnableDefinition};\n\n",
    );

    for function in functions {
        render_input_struct(&mut output, function)?;
    }

    output.push_str("pub(super) static RUNNABLES: &[RunnableDefinition] = &[\n");
    for function in functions {
        let baml_name = function.name.to_string();
        let tool_name = to_snake_case(&baml_name);
        let (input_schema, output_schema) = schemas_for_function(function, definitions);
        writeln!(
            output,
            "    RunnableDefinition {{\n        name: \"{tool_name}\",\n        baml_name: \"{baml_name}\",\n        description: \"Invoke the {baml_name} BAML function.\",\n        input_schema: r#\"{input_schema}\"#,\n        output_schema: r#\"{output_schema}\"#,\n    }},"
        )?;
    }
    output.push_str("];\n\n");

    output.push_str(
        "pub(super) async fn invoke_generated(\n    name: &str,\n    arguments: Value,\n) -> Result<Value, InvokeError> {\n    match name {\n",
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
            schema_for_type(&parameter.ty, definitions, &mut BTreeSet::new()),
        );
        if !is_option(&parameter.ty) {
            required.push(Value::String(name));
        }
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
    let input_schema = json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    });
    let output_schema = schema_for_type(&function.output, definitions, &mut BTreeSet::new());
    (input_schema, output_schema)
}

fn render_dispatch_arm(output: &mut String, function: &FunctionDeclaration) -> Result<()> {
    let baml_name = function.name.to_string();
    let tool_name = to_snake_case(&baml_name);
    let input_name = input_type_name(&baml_name);
    writeln!(output, "        \"{tool_name}\" => {{")?;
    writeln!(
        output,
        "            let input: {input_name}Input = serde_json::from_value(arguments).map_err(|error| InvokeError::InvalidArguments {{ runnable: \"{tool_name}\", message: error.to_string() }})?;"
    )?;
    if function.name == "ExtractDynamicData" {
        writeln!(
            output,
            "            let function = crate::B.{baml_name}.with_type_builder(&{{ let builder = crate::TypeBuilder::new(); builder.add_baml(&input.baml_schema).map_err(|error| InvokeError::InvalidArguments {{ runnable: \"extract_dynamic_data\", message: error.to_string() }})?; builder }});"
        )?;
    } else {
        writeln!(output, "            let function = &crate::B.{baml_name};")?;
    }
    output.push_str("            let result = function.call(");
    for (index, parameter) in function.parameters.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        let field = rust_field_name(&parameter.name.to_string());
        if matches!(parameter.ty, Type::Reference(_)) {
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
}
