use regex::{RegexSet, RegexSetBuilder};

pub(super) struct Filters {
    include: RegexSet,
    exclude: RegexSet,
    top: RegexSet,
    recursive: RegexSet,
}

fn patterns(items: Vec<String>) -> Result<RegexSet, regex::Error> {
    RegexSetBuilder::new(items).case_insensitive(true).dot_matches_new_line(true).build()
}

pub(crate) fn wildcard(pattern: &str) -> String {
    let pattern = if pattern == "*.*" { "*" } else { pattern };
    let escaped = regex::escape(pattern).replace(r"\*", ".*").replace(r"\?", ".");
    format!(r"\A{escaped}\z")
}

impl Filters {
    pub(super) fn new(value: &str) -> Result<Self, regex::Error> {
        let mut include = Vec::new();
        let mut exclude = Vec::new();
        let mut top = Vec::new();
        let mut recursive = Vec::new();
        for token in value.split_whitespace() {
            let (group, body) =
                if let Some(rest) = token.strip_prefix("!+\\").or_else(|| token.strip_prefix("!+/")) {
                    (&mut recursive, rest)
                } else if let Some(rest) = token.strip_prefix("!\\").or_else(|| token.strip_prefix("!/")) {
                    (&mut top, rest)
                } else if let Some(rest) = token.strip_prefix('!') {
                    (&mut exclude, rest)
                } else {
                    (&mut include, token)
                };
            group.extend(body.split(';').filter(|s| !s.is_empty()).map(wildcard));
        }
        Ok(Self {
            include: patterns(include)?,
            exclude: patterns(exclude)?,
            top: patterns(top)?,
            recursive: patterns(recursive)?,
        })
    }

    pub(super) fn accepts_file(&self, name: &str) -> bool {
        (self.include.is_empty() || self.include.is_match(name)) && !self.exclude.is_match(name)
    }

    pub(super) fn accepts_folder(&self, name: &str, at_root: bool) -> bool {
        !(self.recursive.is_match(name) || at_root && self.top.is_match(name))
    }
}
