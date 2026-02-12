use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::schema::errors::{SchemaError, SchemaErrorKind};
use crate::schema::types::{Charset, FieldKind, FieldSpec, Schema};

pub fn parse_schema_file(path: &Path) -> Result<Schema, SchemaError> {
    let content = fs::read_to_string(path)
        .map_err(|err| SchemaError::at_file(path, SchemaErrorKind::ReadFailed(err.to_string())))?;

    parse_schema_text(path, &content)
}

fn parse_schema_text(path: &Path, content: &str) -> Result<Schema, SchemaError> {
    let mut fields = Vec::new();

    for (idx, raw_line) in content.lines().enumerate() {
        let line_number = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        fields.push(parse_field_line(path, line_number, raw_line)?);
    }

    if fields.is_empty() {
        return Err(SchemaError::at_file(path, SchemaErrorKind::EmptySchema));
    }

    Ok(Schema { fields })
}

fn parse_field_line(
    path: &Path,
    line_number: usize,
    raw_line: &str,
) -> Result<FieldSpec, SchemaError> {
    let parts: Vec<&str> = raw_line.split(',').map(str::trim).collect();
    let name = parts.first().copied().unwrap_or_default();
    if name.is_empty() {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::MissingFieldName,
        ));
    }

    if parts.len() < 2 {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::MissingFieldType,
        ));
    }

    let field_type = parts[1].trim().to_ascii_lowercase();
    if field_type.is_empty() {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::MissingFieldType,
        ));
    }

    let mut params = parse_params(path, line_number, raw_line, &parts[2..])?;
    let blank_pct =
        parse_optional_percentage(path, line_number, raw_line, &mut params, "blank_pct")?
            .unwrap_or(0);

    let kind = parse_field_kind(path, line_number, raw_line, &field_type, &mut params)?;

    if let Some((unknown_key, _)) = params.iter().next() {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::UnknownParam(unknown_key.clone()),
        ));
    }

    Ok(FieldSpec {
        name: name.to_string(),
        kind,
        blank_pct,
    })
}

fn parse_params(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    param_parts: &[&str],
) -> Result<BTreeMap<String, String>, SchemaError> {
    let mut params = BTreeMap::new();

    for part in param_parts {
        let token = part.trim();
        if token.is_empty() {
            return Err(line_error(
                path,
                line_number,
                raw_line,
                SchemaErrorKind::InvalidParamFormat(part.to_string()),
            ));
        }

        let (raw_key, raw_value) = token.split_once('=').ok_or_else(|| {
            line_error(
                path,
                line_number,
                raw_line,
                SchemaErrorKind::InvalidParamFormat(token.to_string()),
            )
        })?;
        let key = raw_key.trim();
        let value = raw_value.trim();

        if key.is_empty() {
            return Err(line_error(
                path,
                line_number,
                raw_line,
                SchemaErrorKind::InvalidParamFormat(token.to_string()),
            ));
        }
        if value.is_empty() {
            return Err(line_error(
                path,
                line_number,
                raw_line,
                SchemaErrorKind::MissingParamValue(key.to_string()),
            ));
        }
        if params.insert(key.to_string(), value.to_string()).is_some() {
            return Err(line_error(
                path,
                line_number,
                raw_line,
                SchemaErrorKind::DuplicateParam(key.to_string()),
            ));
        }
    }

    Ok(params)
}

fn parse_field_kind(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    field_type: &str,
    params: &mut BTreeMap<String, String>,
) -> Result<FieldKind, SchemaError> {
    match field_type {
        "int" => parse_int(path, line_number, raw_line, params),
        "float" => parse_float(path, line_number, raw_line, params),
        "bool" => parse_bool(path, line_number, raw_line, params),
        "string" => parse_string(path, line_number, raw_line, params),
        "choice" => parse_choice(path, line_number, raw_line, params),
        "uuid" => Ok(FieldKind::Uuid),
        "ipv4" => Ok(FieldKind::Ipv4),
        "first_name" => Ok(FieldKind::FirstName),
        "last_name" => Ok(FieldKind::LastName),
        "email" => parse_email(params),
        _ => Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::UnknownType(field_type.to_string()),
        )),
    }
}

fn parse_email(params: &mut BTreeMap<String, String>) -> Result<FieldKind, SchemaError> {
    let domain = params.remove("domain");
    let _style = params.remove("style");
    Ok(FieldKind::Email { domain })
}

fn parse_int(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
) -> Result<FieldKind, SchemaError> {
    let min = parse_required_i64(path, line_number, raw_line, params, "min")?;
    let max = parse_required_i64(path, line_number, raw_line, params, "max")?;
    if min > max {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidRange {
                message: "min must be <= max".to_string(),
            },
        ));
    }
    Ok(FieldKind::Int { min, max })
}

fn parse_float(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
) -> Result<FieldKind, SchemaError> {
    let min = parse_required_f64(path, line_number, raw_line, params, "min")?;
    let max = parse_required_f64(path, line_number, raw_line, params, "max")?;
    if min > max {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidRange {
                message: "min must be <= max".to_string(),
            },
        ));
    }

    let decimals_value = take_required_param(path, line_number, raw_line, params, "decimals")?;
    let decimals_raw = decimals_value.parse::<i16>().map_err(|_| {
        line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidDecimals(decimals_value.clone()),
        )
    })?;
    if !(0..=10).contains(&decimals_raw) {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidDecimals(decimals_value),
        ));
    }

    Ok(FieldKind::Float {
        min,
        max,
        decimals: decimals_raw as u8,
    })
}

fn parse_bool(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
) -> Result<FieldKind, SchemaError> {
    let true_pct = parse_required_percentage(path, line_number, raw_line, params, "true_pct")?;
    Ok(FieldKind::Bool { true_pct })
}

fn parse_string(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
) -> Result<FieldKind, SchemaError> {
    let len = parse_required_usize(path, line_number, raw_line, params, "len")?;
    if len == 0 {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidNumber {
                key: "len".to_string(),
                value: "0".to_string(),
            },
        ));
    }

    let charset_value = take_required_param(path, line_number, raw_line, params, "charset")?;
    let charset = match charset_value.as_str() {
        "alpha" => Charset::Alpha,
        "alnum" => Charset::Alnum,
        "hex" => Charset::Hex,
        _ => {
            return Err(line_error(
                path,
                line_number,
                raw_line,
                SchemaErrorKind::InvalidCharset(charset_value),
            ));
        }
    };

    Ok(FieldKind::String { len, charset })
}

fn parse_choice(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
) -> Result<FieldKind, SchemaError> {
    let values_raw = take_required_param(path, line_number, raw_line, params, "values")?;
    let values: Vec<String> = values_raw
        .split('|')
        .map(|value| value.trim().to_string())
        .collect();
    if values.is_empty() || values.iter().any(|value| value.is_empty()) {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::EmptyChoiceValues,
        ));
    }

    let weights = match params.remove("weights") {
        Some(weights_raw) => {
            let weights: Vec<u32> = weights_raw
                .split('|')
                .map(|weight| {
                    weight
                        .trim()
                        .parse::<u32>()
                        .map_err(|_| SchemaErrorKind::InvalidNumber {
                            key: "weights".to_string(),
                            value: weight.trim().to_string(),
                        })
                })
                .collect::<Result<Vec<u32>, SchemaErrorKind>>()
                .map_err(|kind| line_error(path, line_number, raw_line, kind))?;

            if weights.len() != values.len() {
                return Err(line_error(
                    path,
                    line_number,
                    raw_line,
                    SchemaErrorKind::InvalidWeightsLength {
                        values_len: values.len(),
                        weights_len: weights.len(),
                    },
                ));
            }
            if weights.iter().all(|weight| *weight == 0) {
                return Err(line_error(
                    path,
                    line_number,
                    raw_line,
                    SchemaErrorKind::WeightsAllZero,
                ));
            }
            Some(weights)
        }
        None => None,
    };

    Ok(FieldKind::Choice { values, weights })
}

fn parse_required_i64(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
    key: &str,
) -> Result<i64, SchemaError> {
    let value = take_required_param(path, line_number, raw_line, params, key)?;
    value.parse::<i64>().map_err(|_| {
        line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidNumber {
                key: key.to_string(),
                value,
            },
        )
    })
}

fn parse_required_f64(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
    key: &str,
) -> Result<f64, SchemaError> {
    let value = take_required_param(path, line_number, raw_line, params, key)?;
    let parsed = value.parse::<f64>().map_err(|_| {
        line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidNumber {
                key: key.to_string(),
                value: value.clone(),
            },
        )
    })?;
    if !parsed.is_finite() {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidNumber {
                key: key.to_string(),
                value,
            },
        ));
    }
    Ok(parsed)
}

fn parse_required_usize(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
    key: &str,
) -> Result<usize, SchemaError> {
    let value = take_required_param(path, line_number, raw_line, params, key)?;
    value.parse::<usize>().map_err(|_| {
        line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidNumber {
                key: key.to_string(),
                value,
            },
        )
    })
}

fn parse_required_percentage(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
    key: &str,
) -> Result<u8, SchemaError> {
    let value = take_required_param(path, line_number, raw_line, params, key)?;
    parse_percentage(path, line_number, raw_line, key, &value)
}

fn parse_optional_percentage(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
    key: &str,
) -> Result<Option<u8>, SchemaError> {
    match params.remove(key) {
        Some(value) => parse_percentage(path, line_number, raw_line, key, &value).map(Some),
        None => Ok(None),
    }
}

fn parse_percentage(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    key: &str,
    value: &str,
) -> Result<u8, SchemaError> {
    let parsed = value.parse::<i16>().map_err(|_| {
        line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidPercentage {
                key: key.to_string(),
                value: value.to_string(),
            },
        )
    })?;
    if !(0..=100).contains(&parsed) {
        return Err(line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::InvalidPercentage {
                key: key.to_string(),
                value: value.to_string(),
            },
        ));
    }
    Ok(parsed as u8)
}

fn take_required_param(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    params: &mut BTreeMap<String, String>,
    key: &str,
) -> Result<String, SchemaError> {
    params.remove(key).ok_or_else(|| {
        line_error(
            path,
            line_number,
            raw_line,
            SchemaErrorKind::MissingRequiredParam(key.to_string()),
        )
    })
}

fn line_error(
    path: &Path,
    line_number: usize,
    raw_line: &str,
    kind: SchemaErrorKind,
) -> SchemaError {
    SchemaError::at_line(path, line_number, raw_line, kind)
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::path::PathBuf;
    use std::process;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::parse_schema_file;
    use crate::schema::errors::SchemaErrorKind;
    use crate::schema::types::{Charset, FieldKind, FieldSpec, Schema};

    #[test]
    fn comments_and_blank_lines_are_ignored() {
        let schema = parse_from_temp(
            "comments_blank",
            "\n# comment\n\nid,int,min=1,max=10\n   \n# done\n",
        )
        .expect("schema should parse");

        assert_eq!(schema.fields.len(), 1);
        assert_eq!(schema.fields[0].name, "id");
    }

    #[test]
    fn trims_whitespace_around_tokens() {
        let schema = parse_from_temp(
            "trim",
            "  id  ,  int , min = 1 , max = 10 , blank_pct = 7  ",
        )
        .expect("schema should parse");

        assert_eq!(schema.fields.len(), 1);
        assert_eq!(schema.fields[0].blank_pct, 7);
        assert_eq!(schema.fields[0].kind, FieldKind::Int { min: 1, max: 10 });
    }

    #[test]
    fn golden_schema_parses_expected_structure() {
        let input = "id,int,min=1,max=1000\n\
score,float,min=0,max=100,decimals=2\n\
active,bool,true_pct=80\n\
token,string,len=16,charset=hex\n\
status,choice,values=active|pending|blocked,weights=80|15|5,blank_pct=5\n";
        let schema = parse_from_temp("golden", input).expect("schema should parse");

        let expected = Schema {
            fields: vec![
                FieldSpec {
                    name: "id".to_string(),
                    kind: FieldKind::Int { min: 1, max: 1000 },
                    blank_pct: 0,
                },
                FieldSpec {
                    name: "score".to_string(),
                    kind: FieldKind::Float {
                        min: 0.0,
                        max: 100.0,
                        decimals: 2,
                    },
                    blank_pct: 0,
                },
                FieldSpec {
                    name: "active".to_string(),
                    kind: FieldKind::Bool { true_pct: 80 },
                    blank_pct: 0,
                },
                FieldSpec {
                    name: "token".to_string(),
                    kind: FieldKind::String {
                        len: 16,
                        charset: Charset::Hex,
                    },
                    blank_pct: 0,
                },
                FieldSpec {
                    name: "status".to_string(),
                    kind: FieldKind::Choice {
                        values: vec![
                            "active".to_string(),
                            "pending".to_string(),
                            "blocked".to_string(),
                        ],
                        weights: Some(vec![80, 15, 5]),
                    },
                    blank_pct: 5,
                },
            ],
        };
        assert_eq!(schema, expected);
    }

    #[test]
    fn rejects_unknown_type() {
        let err = parse_from_temp("unknown_type", "id,wat,min=1,max=2").expect_err("should fail");
        assert_eq!(err.line_number, 1);
        assert!(matches!(err.kind, SchemaErrorKind::UnknownType(ref t) if t == "wat"));
    }

    #[test]
    fn rejects_bad_numbers() {
        let err = parse_from_temp("bad_number", "id,int,min=nope,max=2").expect_err("should fail");
        assert!(matches!(
            err.kind,
            SchemaErrorKind::InvalidNumber { ref key, ref value } if key == "min" && value == "nope"
        ));
    }

    #[test]
    fn rejects_choice_weight_length_mismatch() {
        let err = parse_from_temp("weight_len", "status,choice,values=a|b|c,weights=10|20")
            .expect_err("should fail");
        assert!(matches!(
            err.kind,
            SchemaErrorKind::InvalidWeightsLength {
                values_len: 3,
                weights_len: 2
            }
        ));
    }

    #[test]
    fn validates_blank_pct_and_true_pct_boundaries() {
        let valid = "a,bool,true_pct=0,blank_pct=100\nb,bool,true_pct=100,blank_pct=0\n";
        parse_from_temp("pct_valid", valid).expect("boundary values should parse");

        let err_true =
            parse_from_temp("pct_true_invalid", "a,bool,true_pct=101").expect_err("should fail");
        assert!(matches!(
            err_true.kind,
            SchemaErrorKind::InvalidPercentage { ref key, ref value }
            if key == "true_pct" && value == "101"
        ));

        let err_blank = parse_from_temp("pct_blank_invalid", "id,int,min=1,max=2,blank_pct=120")
            .expect_err("should fail");
        assert!(matches!(
            err_blank.kind,
            SchemaErrorKind::InvalidPercentage { ref key, ref value }
            if key == "blank_pct" && value == "120"
        ));
    }

    #[test]
    fn rejects_schema_with_only_comments() {
        let err = parse_from_temp("empty", "\n# only comments\n\n").expect_err("should fail");
        assert!(matches!(err.kind, SchemaErrorKind::EmptySchema));
    }

    #[test]
    fn parses_popular_types() {
        let schema = parse_from_temp(
            "popular_types",
            "id,uuid\n\
ip,ipv4\n\
first,first_name\n\
last,last_name\n\
mail,email,domain=example.com\n",
        )
        .expect("schema should parse");

        assert!(matches!(schema.fields[0].kind, FieldKind::Uuid));
        assert!(matches!(schema.fields[1].kind, FieldKind::Ipv4));
        assert!(matches!(schema.fields[2].kind, FieldKind::FirstName));
        assert!(matches!(schema.fields[3].kind, FieldKind::LastName));
        assert!(matches!(
            schema.fields[4].kind,
            FieldKind::Email {
                domain: Some(ref d)
            } if d == "example.com"
        ));
    }

    fn parse_from_temp(
        test_name: &str,
        content: &str,
    ) -> Result<Schema, crate::schema::errors::SchemaError> {
        let path = temp_schema_path(test_name);
        fs::write(&path, content).expect("temp schema write should succeed");
        let result = parse_schema_file(&path);
        let _ = fs::remove_file(&path);
        result
    }

    fn temp_schema_path(test_name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();
        env::temp_dir().join(format!(
            "mockabro_schema_{test_name}_{}_{}.mab",
            process::id(),
            nanos
        ))
    }
}
