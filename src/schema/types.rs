#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    pub fields: Vec<FieldSpec>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldSpec {
    pub name: String,
    pub kind: FieldKind,
    pub blank_pct: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FieldKind {
    Int {
        min: i64,
        max: i64,
    },
    Float {
        min: f64,
        max: f64,
        decimals: u8,
    },
    Bool {
        true_pct: u8,
    },
    String {
        len: usize,
        charset: Charset,
    },
    Choice {
        values: Vec<String>,
        weights: Option<Vec<u32>>,
    },
    Uuid,
    Ipv4,
    FirstName,
    LastName,
    Email {
        domain: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Charset {
    Alpha,
    Alnum,
    Hex,
}
