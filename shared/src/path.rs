use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{collections::HashMap, str::FromStr};

pub fn path_string(vec: Vec<SegmentInfo>) -> String {
    vec.iter()
        .map(|x| match x {
            SegmentInfo::Constant(value) => value.clone(),
            SegmentInfo::Capture(name) => format!("{{{}}}", name),
        })
        .rev()
        .fold(String::new(), |acc, x| format!("{}/{}", acc, x))
}

pub fn pattern_path_string(vec: Vec<PatternSegmentInfo>) -> String {
    vec.iter()
        .map(|x| match x {
            PatternSegmentInfo::Constant(value) => value.clone(),
            PatternSegmentInfo::Capture(name) => format!("{{{}}}", name),
        })
        .rev()
        .fold(String::new(), |acc, x| format!("{}/{}", acc, x))
}

pub enum SegmentInfo {
    Constant(String),
    Capture(String),
}

pub enum PatternSegmentInfo {
    Constant(String),
    Capture(String),
}

pub trait Path: Serialize + DeserializeOwned + 'static {
    fn get_path_pattern() -> Vec<PatternSegmentInfo>;
    fn get_path(&self) -> Vec<SegmentInfo>;
    fn construct(map: &mut HashMap<String, String>) -> Result<Self, String>;
}

pub trait PathSegment: Path {
    type Prev: Path;
    fn get_prev(&self) -> &Self::Prev;
}

pub trait PathConstant: PathSegment {
    const VALUE: &'static str;
    fn new(prev: Self::Prev) -> Self;
}

pub trait PathCapture: PathSegment {
    type Type: ToString + FromStr;
    const NAME: &'static str;
    fn new(value: Self::Type, prev: Self::Prev) -> Self;
}

#[derive(Serialize, Deserialize)]
pub struct PathRoot;
impl Path for PathRoot {
    fn get_path_pattern() -> Vec<PatternSegmentInfo> {
        vec![]
    }

    fn get_path(&self) -> Vec<SegmentInfo> {
        vec![]
    }

    fn construct(_map: &mut HashMap<String, String>) -> Result<Self, String> {
        Ok(PathRoot)
    }
}
