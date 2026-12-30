use anyhow::{Context, Result};
use pcre2::bytes::{Regex, RegexBuilder};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct Pattern {
    pub(super) pattern: String,
    pub(super) names: Vec<String>,
    pub(super) groups: Vec<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct Definition {
    pub(super) comment: String,
    pub(super) function: Option<Pattern>,
    pub(super) group: Option<Pattern>,
    pub(super) method: Option<Pattern>,
    pub(super) open: String,
    pub(super) close: String,
}

pub(super) struct Rule {
    pub main: Regex,
    pub names: Vec<Regex>,
    pub groups: Vec<Regex>,
}

pub(super) struct Parser {
    pub comment: Option<Regex>,
    pub function: Option<Rule>,
    pub group: Option<Rule>,
    pub method: Option<Rule>,
    pub boundaries: Option<(Regex, Regex)>,
}

static DEFINITIONS: LazyLock<BTreeMap<String, Definition>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../assets/function_list.json")).unwrap_or_default());

fn compile(pattern: &str) -> Result<Regex> {
    let pattern = pattern.replace(r"\<", r"\b(?=\w)").replace(r"\>", r"(?<=\w)\b");
    RegexBuilder::new()
        .caseless(true)
        .multi_line(true)
        .dotall(true)
        .utf(true)
        .ucp(true)
        .build(&pattern)
        .context("Invalid function list expression")
}

impl Pattern {
    fn rule(&self) -> Result<Rule> {
        Ok(Rule {
            main: compile(&self.pattern)?,
            names: self.names.iter().map(|s| compile(s)).collect::<Result<_>>()?,
            groups: self.groups.iter().map(|s| compile(s)).collect::<Result<_>>()?,
        })
    }
}

impl Definition {
    pub(super) fn parser(&self) -> Result<Parser> {
        Ok(Parser {
            comment: (!self.comment.is_empty()).then(|| compile(&self.comment)).transpose()?,
            function: self.function.as_ref().map(Pattern::rule).transpose()?,
            group: self.group.as_ref().map(Pattern::rule).transpose()?,
            method: self.method.as_ref().map(Pattern::rule).transpose()?,
            boundaries: if self.open.is_empty() || self.close.is_empty() {
                None
            } else {
                Some((compile(&self.open)?, compile(&self.close)?))
            },
        })
    }
}

pub(super) fn get(id: &str) -> Option<&'static Definition> {
    let key = match id {
        "JAVASCRIPT" => "JS",
        "FORTRAN77" => "FORTRAN_77",
        "AUTOIT" => "AU3",
        _ => id,
    };
    DEFINITIONS.get(key)
}

#[cfg(test)]
pub(super) fn validate() -> Result<usize> {
    for (name, def) in DEFINITIONS.iter() {
        def.parser().with_context(|| name.clone())?;
    }
    Ok(DEFINITIONS.len())
}
