use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufWriter, Write};

use csv::WriterBuilder;
use rand::distributions::{Distribution, WeightedIndex};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::cli::parse::GenerateArgs;
use crate::generator::errors::GenError;
use crate::schema::parse::parse_schema_file;
use crate::schema::types::{Charset, FieldKind, FieldSpec, Schema};

const ALPHA_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const ALNUM_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const HEX_CHARS: &[u8] = b"0123456789abcdef";
const DEFAULT_EMAIL_DOMAINS: &[&str] = &["example.com", "test.local", "mail.com"];
const RANDOM_EMAIL_LOCAL_LEN: usize = 10;

const FIRST_NAMES: &[&str] = &[
    "James",
    "Mary",
    "John",
    "Patricia",
    "Robert",
    "Jennifer",
    "Michael",
    "Linda",
    "William",
    "Elizabeth",
    "David",
    "Barbara",
    "Richard",
    "Susan",
    "Joseph",
    "Jessica",
    "Thomas",
    "Sarah",
    "Charles",
    "Karen",
    "Christopher",
    "Nancy",
    "Daniel",
    "Lisa",
    "Matthew",
    "Betty",
    "Anthony",
    "Margaret",
    "Mark",
    "Sandra",
    "Donald",
    "Ashley",
    "Steven",
    "Kimberly",
    "Paul",
    "Emily",
    "Andrew",
    "Donna",
    "Joshua",
    "Michelle",
    "Kenneth",
    "Dorothy",
    "Kevin",
    "Carol",
    "Brian",
    "Amanda",
    "George",
    "Melissa",
    "Edward",
    "Deborah",
    "Ronald",
    "Stephanie",
    "Timothy",
    "Rebecca",
    "Jason",
    "Laura",
    "Jeffrey",
    "Sharon",
    "Ryan",
    "Cynthia",
];

const LAST_NAMES: &[&str] = &[
    "Smith",
    "Johnson",
    "Williams",
    "Brown",
    "Jones",
    "Garcia",
    "Miller",
    "Davis",
    "Rodriguez",
    "Martinez",
    "Hernandez",
    "Lopez",
    "Gonzalez",
    "Wilson",
    "Anderson",
    "Thomas",
    "Taylor",
    "Moore",
    "Jackson",
    "Martin",
    "Lee",
    "Perez",
    "Thompson",
    "White",
    "Harris",
    "Sanchez",
    "Clark",
    "Ramirez",
    "Lewis",
    "Robinson",
    "Walker",
    "Young",
    "Allen",
    "King",
    "Wright",
    "Scott",
    "Torres",
    "Nguyen",
    "Hill",
    "Flores",
    "Green",
    "Adams",
    "Nelson",
    "Baker",
    "Hall",
    "Rivera",
    "Campbell",
    "Mitchell",
    "Carter",
    "Roberts",
    "Gomez",
    "Phillips",
    "Evans",
    "Turner",
    "Diaz",
    "Parker",
    "Cruz",
    "Edwards",
    "Collins",
    "Reyes",
];

pub fn run_generate(args: &GenerateArgs) -> Result<(), GenError> {
    let schema = parse_schema_file(&args.schema)?;

    match &args.out {
        Some(path) => {
            let file = File::create(path).map_err(|source| GenError::OpenOutput {
                path: path.clone(),
                source,
            })?;
            let writer = BufWriter::new(file);
            write_schema_csv(
                writer,
                &schema,
                args.rows,
                args.seed,
                args.delimiter,
                !args.no_header,
            )
        }
        None => {
            let stdout = io::stdout();
            let writer = BufWriter::new(stdout.lock());
            write_schema_csv(
                writer,
                &schema,
                args.rows,
                args.seed,
                args.delimiter,
                !args.no_header,
            )
        }
    }
}

pub fn write_schema_csv<W: Write>(
    writer: W,
    schema: &Schema,
    rows: u64,
    seed: u64,
    delimiter: u8,
    include_header: bool,
) -> Result<(), GenError> {
    let mut csv_writer = WriterBuilder::new()
        .delimiter(delimiter)
        .from_writer(writer);
    let weighted_choices = build_weighted_choices(schema)?;

    if include_header {
        csv_writer.write_record(schema.fields.iter().map(|field| field.name.as_str()))?;
    }

    let mut rng = StdRng::seed_from_u64(seed);
    for _ in 0..rows {
        let mut record = Vec::with_capacity(schema.fields.len());
        let mut context: HashMap<&str, String> = HashMap::with_capacity(schema.fields.len());
        for (field_index, field) in schema.fields.iter().enumerate() {
            let weighted = weighted_choices[field_index].as_ref();
            let value = generate_field_value(field, weighted, &context, &mut rng)?;
            context.insert(field.name.as_str(), value.clone());
            record.push(value);
        }
        csv_writer.write_record(record)?;
    }

    csv_writer.flush()?;
    Ok(())
}

fn build_weighted_choices(schema: &Schema) -> Result<Vec<Option<WeightedIndex<u32>>>, GenError> {
    let mut weighted_choices = Vec::with_capacity(schema.fields.len());

    for field in &schema.fields {
        match &field.kind {
            FieldKind::Choice {
                weights: Some(weights),
                ..
            } => {
                let distribution = WeightedIndex::new(weights).map_err(|err| {
                    GenError::InvalidGeneratorConfig {
                        field: field.name.clone(),
                        message: err.to_string(),
                    }
                })?;
                weighted_choices.push(Some(distribution));
            }
            _ => weighted_choices.push(None),
        }
    }

    Ok(weighted_choices)
}

fn generate_field_value(
    field: &FieldSpec,
    weighted_choice: Option<&WeightedIndex<u32>>,
    context: &HashMap<&str, String>,
    rng: &mut StdRng,
) -> Result<String, GenError> {
    if roll_probability(field.blank_pct, rng) {
        return Ok(String::new());
    }

    let value = match &field.kind {
        FieldKind::Int { min, max } => rng.gen_range(*min..=*max).to_string(),
        FieldKind::Float { min, max, decimals } => {
            let value = if min == max {
                *min
            } else {
                rng.gen_range(*min..*max)
            };
            format!("{value:.*}", *decimals as usize)
        }
        FieldKind::Bool { true_pct } => {
            if roll_probability(*true_pct, rng) {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        FieldKind::String { len, charset } => generate_string(*len, charset, rng),
        FieldKind::Choice { values, weights } => {
            let index = if weights.is_some() {
                weighted_choice
                    .ok_or_else(|| GenError::InvalidGeneratorConfig {
                        field: field.name.clone(),
                        message: "missing weighted distribution".to_string(),
                    })?
                    .sample(rng)
            } else {
                rng.gen_range(0..values.len())
            };
            values[index].clone()
        }
        FieldKind::Uuid => generate_uuid_v4(rng),
        FieldKind::Ipv4 => generate_ipv4(rng),
        FieldKind::FirstName => pick_from_list(FIRST_NAMES, rng).to_string(),
        FieldKind::LastName => pick_from_list(LAST_NAMES, rng).to_string(),
        FieldKind::Email { domain } => generate_email(domain.as_deref(), context, rng),
    };

    Ok(value)
}

fn generate_string(len: usize, charset: &Charset, rng: &mut StdRng) -> String {
    let source = match charset {
        Charset::Alpha => ALPHA_CHARS,
        Charset::Alnum => ALNUM_CHARS,
        Charset::Hex => HEX_CHARS,
    };

    let mut output = String::with_capacity(len);
    for _ in 0..len {
        let idx = rng.gen_range(0..source.len());
        output.push(source[idx] as char);
    }
    output
}

fn generate_email(
    domain: Option<&str>,
    context: &HashMap<&str, String>,
    rng: &mut StdRng,
) -> String {
    let first = context
        .get("first_name")
        .map(String::as_str)
        .unwrap_or_default();
    let last = context
        .get("last_name")
        .map(String::as_str)
        .unwrap_or_default();

    let local = if !first.is_empty() && !last.is_empty() {
        let first_clean = sanitize_email_piece(first);
        let last_clean = sanitize_email_piece(last);
        if !first_clean.is_empty() && !last_clean.is_empty() {
            format!("{first_clean}.{last_clean}")
        } else {
            generate_string(RANDOM_EMAIL_LOCAL_LEN, &Charset::Alnum, rng).to_ascii_lowercase()
        }
    } else {
        generate_string(RANDOM_EMAIL_LOCAL_LEN, &Charset::Alnum, rng).to_ascii_lowercase()
    };

    let domain = match domain {
        Some(value) => value.to_string(),
        None => pick_from_list(DEFAULT_EMAIL_DOMAINS, rng).to_string(),
    };

    format!("{local}@{domain}")
}

fn sanitize_email_piece(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        }
    }
    out
}

fn generate_uuid_v4(rng: &mut StdRng) -> String {
    let mut bytes = [0u8; 16];
    rng.fill(&mut bytes);

    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15]
    )
}

fn generate_ipv4(rng: &mut StdRng) -> String {
    let a: u8 = rng.gen_range(0..=255);
    let b: u8 = rng.gen_range(0..=255);
    let c: u8 = rng.gen_range(0..=255);
    let d: u8 = rng.gen_range(0..=255);
    format!("{a}.{b}.{c}.{d}")
}

fn pick_from_list<'a>(values: &'a [&str], rng: &mut StdRng) -> &'a str {
    let idx = rng.gen_range(0..values.len());
    values[idx]
}

fn roll_probability(pct: u8, rng: &mut StdRng) -> bool {
    if pct == 0 {
        return false;
    }
    if pct >= 100 {
        return true;
    }
    let roll: u8 = rng.gen_range(0..100);
    roll < pct
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::path::PathBuf;
    use std::process;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{sanitize_email_piece, write_schema_csv};
    use crate::schema::parse::parse_schema_file;
    use crate::schema::types::{Charset, FieldKind, FieldSpec, Schema};

    #[test]
    fn deterministic_output_seed_1_rows_3() {
        let schema = Schema {
            fields: vec![
                FieldSpec {
                    name: "id".to_string(),
                    kind: FieldKind::Int { min: 1, max: 3 },
                    blank_pct: 0,
                },
                FieldSpec {
                    name: "active".to_string(),
                    kind: FieldKind::Bool { true_pct: 50 },
                    blank_pct: 0,
                },
                FieldSpec {
                    name: "token".to_string(),
                    kind: FieldKind::String {
                        len: 4,
                        charset: Charset::Hex,
                    },
                    blank_pct: 0,
                },
            ],
        };

        let mut first = Vec::new();
        let mut second = Vec::new();

        write_schema_csv(&mut first, &schema, 3, 1, b',', true)
            .expect("first csv generation should succeed");
        write_schema_csv(&mut second, &schema, 3, 1, b',', true)
            .expect("second csv generation should succeed");

        assert_eq!(first, second);

        let text = String::from_utf8(first).expect("csv output should be valid utf-8");
        assert_eq!(text.lines().count(), 4);
        assert!(text.starts_with("id,active,token\n"));
    }

    #[test]
    fn blank_pct_hundred_emits_empty_fields() {
        let schema = Schema {
            fields: vec![FieldSpec {
                name: "status".to_string(),
                kind: FieldKind::Choice {
                    values: vec!["a".to_string(), "b".to_string()],
                    weights: None,
                },
                blank_pct: 100,
            }],
        };

        let mut out = Vec::new();
        write_schema_csv(&mut out, &schema, 3, 1, b',', false)
            .expect("csv generation should succeed");

        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(out.as_slice());
        let records = reader
            .records()
            .collect::<Result<Vec<csv::StringRecord>, csv::Error>>()
            .expect("csv parsing should succeed");

        assert_eq!(records.len(), 3);
        assert!(records.iter().all(|record| record.get(0) == Some("")));
    }

    #[test]
    fn fixed_seed_schema_file_output_snapshot() {
        let schema_path = temp_schema_path("snapshot");
        let schema_text = "id,int,min=1,max=3\n\
score,float,min=0,max=1,decimals=2\n\
active,bool,true_pct=50\n\
token,string,len=4,charset=hex\n";
        fs::write(&schema_path, schema_text).expect("temp schema write should succeed");

        let schema = parse_schema_file(&schema_path).expect("schema should parse");
        let _ = fs::remove_file(&schema_path);

        let mut out = Vec::new();
        write_schema_csv(&mut out, &schema, 3, 1, b',', true)
            .expect("csv generation should succeed");
        let actual = String::from_utf8(out).expect("csv output should be valid utf-8");

        let expected = "id,score,active,token\n\
3,0.43,true,c822\n\
2,0.21,false,6e4f\n\
1,0.26,false,7061\n";
        assert_eq!(actual, expected);
    }

    #[test]
    fn uuid_format_is_v4_and_rfc_variant() {
        let schema = Schema {
            fields: vec![FieldSpec {
                name: "uid".to_string(),
                kind: FieldKind::Uuid,
                blank_pct: 0,
            }],
        };

        let mut out = Vec::new();
        write_schema_csv(&mut out, &schema, 1, 42, b',', false)
            .expect("csv generation should succeed");
        let text = String::from_utf8(out).expect("csv output should be valid utf-8");
        let uuid = text.trim();

        assert_eq!(uuid.len(), 36);
        assert_eq!(uuid.as_bytes()[8], b'-');
        assert_eq!(uuid.as_bytes()[13], b'-');
        assert_eq!(uuid.as_bytes()[18], b'-');
        assert_eq!(uuid.as_bytes()[23], b'-');
        assert_eq!(uuid.as_bytes()[14], b'4');
        assert!(matches!(uuid.as_bytes()[19], b'8' | b'9' | b'a' | b'b'));
        assert!(uuid.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '-'));
    }

    #[test]
    fn ipv4_format_has_four_octets_in_range() {
        let schema = Schema {
            fields: vec![FieldSpec {
                name: "ip".to_string(),
                kind: FieldKind::Ipv4,
                blank_pct: 0,
            }],
        };

        let mut out = Vec::new();
        write_schema_csv(&mut out, &schema, 1, 7, b',', false)
            .expect("csv generation should succeed");
        let text = String::from_utf8(out).expect("csv output should be valid utf-8");
        let ip = text.trim();

        let octets: Vec<&str> = ip.split('.').collect();
        assert_eq!(octets.len(), 4);
        for octet in octets {
            let value = octet.parse::<u16>().expect("octet should parse as u16");
            assert!(value <= 255);
        }
    }

    #[test]
    fn email_derives_from_first_and_last_name() {
        let schema = Schema {
            fields: vec![
                FieldSpec {
                    name: "first_name".to_string(),
                    kind: FieldKind::FirstName,
                    blank_pct: 0,
                },
                FieldSpec {
                    name: "last_name".to_string(),
                    kind: FieldKind::LastName,
                    blank_pct: 0,
                },
                FieldSpec {
                    name: "email".to_string(),
                    kind: FieldKind::Email {
                        domain: Some("example.com".to_string()),
                    },
                    blank_pct: 0,
                },
            ],
        };

        let mut out = Vec::new();
        write_schema_csv(&mut out, &schema, 1, 3, b',', false)
            .expect("csv generation should succeed");

        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(out.as_slice());
        let record = reader
            .records()
            .next()
            .expect("one row should be present")
            .expect("csv row should parse");

        let first = record.get(0).expect("first name should be present");
        let last = record.get(1).expect("last name should be present");
        let email = record.get(2).expect("email should be present");
        assert!(email.contains('@'));
        assert!(email.ends_with("@example.com"));

        let expected_local = format!(
            "{}.{}",
            sanitize_email_piece(first),
            sanitize_email_piece(last)
        );
        let local = email.split('@').next().expect("email local should exist");
        assert_eq!(local, expected_local);
    }

    #[test]
    fn deterministic_snapshot_with_popular_types() {
        let schema_path = temp_schema_path("popular_types_snapshot");
        let schema_text = "uid,uuid\n\
ip,ipv4\n\
first_name,first_name\n\
last_name,last_name\n\
email,email\n";
        fs::write(&schema_path, schema_text).expect("temp schema write should succeed");
        let schema = parse_schema_file(&schema_path).expect("schema should parse");
        let _ = fs::remove_file(&schema_path);

        let mut out = Vec::new();
        write_schema_csv(&mut out, &schema, 2, 11, b',', true)
            .expect("csv generation should succeed");
        let actual = String::from_utf8(out).expect("csv output should be valid utf-8");

        let expected = "uid,ip,first_name,last_name,email\n\
8357dc39-635c-4546-a250-128fac3a04c3,235.97.176.184,Anthony,Gomez,anthony.gomez@mail.com\n\
4eaee95c-ee4e-4fc1-a910-d0902d469be5,25.168.133.201,Lisa,Cruz,lisa.cruz@mail.com\n";
        assert_eq!(actual, expected);
    }

    fn temp_schema_path(test_name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();
        env::temp_dir().join(format!(
            "mockabro_generator_{test_name}_{}_{}.mab",
            process::id(),
            nanos
        ))
    }
}
