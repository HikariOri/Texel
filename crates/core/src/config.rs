use crate::{
    BUILTIN_ENV_ATTRS, CONTAINERS, DiagResult, Diagnostic, ENVIRONMENTS, PROVABLE_ENVIRONMENTS,
    RESERVED_ENV_NAMES, SourceSpan, default_numbered, env_label, valid_attr_name, valid_env_name,
    valid_id, validate_rel_posix_path,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(skip)]
    pub publication: Option<Publication>,
    pub schema_version: u32,
    pub project: ProjectConfig,
    #[serde(default)]
    pub math: MathConfig,
    #[serde(default)]
    pub numbering: NumberingConfig,
    #[serde(default)]
    pub bibliography: BibliographyConfig,
    #[serde(default)]
    pub notebook: NotebookConfig,
    #[serde(default)]
    pub theme: ThemeConfig,
    #[serde(default)]
    pub graph: GraphConfig,
    #[serde(default)]
    pub environments: BTreeMap<String, EnvironmentConfig>,
}

fn default_max_local_nodes() -> usize {
    300
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphConfig {
    #[serde(default = "default_max_local_nodes")]
    pub max_local_nodes: usize,
}

impl Default for GraphConfig {
    fn default() -> Self {
        Self {
            max_local_nodes: default_max_local_nodes(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomAttrType {
    String,
    Bool,
    Int,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomAttrConfig {
    #[serde(rename = "type")]
    pub attr_type: CustomAttrType,
    #[serde(default)]
    pub required: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnvironmentConfig {
    pub title: String,
    #[serde(default)]
    pub numbered: Option<bool>,
    #[serde(default)]
    pub counter: Option<String>,
    #[serde(default)]
    pub style: Option<String>,
    #[serde(default)]
    pub attributes: BTreeMap<String, CustomAttrConfig>,
}

impl EnvironmentConfig {
    pub fn resolved_numbered(&self, in_counter_members: bool) -> bool {
        self.numbered
            .unwrap_or(self.counter.is_some() || in_counter_members)
    }

    pub fn resolved_style<'a>(&'a self, name: &'a str) -> &'a str {
        self.style.as_deref().unwrap_or(name)
    }
}

impl Config {
    /// All v2 books publish one page per chapter. Appendices remain independent.
    pub fn chapter_page(&self, part_id: &str) -> bool {
        part_id != BACK_PART && self.publication.as_ref().is_some_and(|p| !p.article)
    }

    /// Work-relative page path, without an object or section fragment.
    pub fn section_page_path(&self, part: &str, chapter: &str, section: &str) -> String {
        if self.chapter_page(part) {
            format!("chapters/{chapter}.html")
        } else if self.publication.as_ref().is_some_and(|p| p.article) {
            "index.html".into()
        } else {
            format!("pages/{section}.html")
        }
    }

    pub fn resolved_counters(&self) -> DiagResult<BTreeMap<String, CounterConfig>> {
        self.numbering
            .resolved_counters_with_envs(&self.environments)
    }

    pub fn env_default_numbered(&self, env: &str) -> bool {
        if let Some(cfg) = self.environments.get(env) {
            let in_members = self
                .numbering
                .counters
                .values()
                .any(|c| c.members.iter().any(|m| m == env));
            return cfg.resolved_numbered(in_members);
        }
        default_numbered(env)
    }

    pub fn env_display_label<'a>(&'a self, env: &'a str, zh: bool) -> &'a str {
        if let Some(cfg) = self.environments.get(env) {
            return cfg.title.as_str();
        }
        env_label(env, zh)
    }

    pub fn env_style<'a>(&'a self, env: &'a str) -> &'a str {
        if let Some(cfg) = self.environments.get(env) {
            return cfg.resolved_style(env);
        }
        env
    }

    pub fn is_provable_env(&self, env: &str) -> bool {
        if PROVABLE_ENVIRONMENTS.contains(&env) {
            return true;
        }
        if let Some(cfg) = self.environments.get(env) {
            if cfg.counter.as_deref() == Some("theorem") {
                return true;
            }
            if let Some(thm_counter) = self.numbering.counters.get("theorem")
                && thm_counter.members.iter().any(|m| m == env)
            {
                return true;
            }
        }
        false
    }
}

fn default_python() -> String {
    "python".into()
}
fn default_kernel_name() -> String {
    "python3".into()
}
fn default_timeout_sec() -> u64 {
    120
}
fn default_total_timeout_sec() -> u64 {
    600
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotebookConfig {
    #[serde(default = "default_python")]
    pub python: String,
    #[serde(default = "default_kernel_name")]
    pub kernel_name: String,
    #[serde(default = "default_timeout_sec")]
    pub timeout_sec: u64,
    #[serde(default = "default_total_timeout_sec")]
    pub total_timeout_sec: u64,
    #[serde(default = "yes")]
    pub echo: bool,
    #[serde(default = "yes")]
    pub output: bool,
    #[serde(default = "yes")]
    pub eval: bool,
    #[serde(default = "yes")]
    pub warning: bool,
    #[serde(default = "yes")]
    pub cache: bool,
    #[serde(default)]
    pub inputs: Vec<String>,
}

impl Default for NotebookConfig {
    fn default() -> Self {
        Self {
            python: default_python(),
            kernel_name: default_kernel_name(),
            timeout_sec: default_timeout_sec(),
            total_timeout_sec: default_total_timeout_sec(),
            echo: true,
            output: true,
            eval: true,
            warning: true,
            cache: true,
            inputs: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BibliographyScope {
    #[default]
    Book,
    Chapter,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BibliographyConfig {
    #[serde(default)]
    pub sources: Vec<String>,
    #[serde(default)]
    pub style: Option<String>,
    #[serde(default)]
    pub scope: BibliographyScope,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    pub title: String,
    #[serde(default = "language")]
    pub language: String,
    #[serde(default = "output")]
    pub output: String,
}

fn language() -> String {
    "zh-CN".into()
}
fn output() -> String {
    "dist/html".into()
}
fn default_renderer() -> String {
    "mathjax".into()
}
fn yes() -> bool {
    true
}
pub const BUILTIN_THEMES: &[&str] = &[
    "default",
    "github",
    "newsprint",
    "night",
    "pixyll",
    "whitey",
    "academic",
];

pub fn is_supported_theme(name: &str) -> bool {
    BUILTIN_THEMES.contains(&name)
}

fn theme() -> String {
    "default".into()
}
fn roman() -> String {
    "roman".into()
}
fn global_chapter() -> String {
    "global".into()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MathMode {
    #[default]
    Dynamic,
    Static,
}

impl MathMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dynamic => "dynamic",
            Self::Static => "static",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MathConfig {
    #[serde(default, skip_serializing_if = "MathFont::legacy")]
    pub font: MathFont,
    #[serde(default = "default_renderer")]
    pub renderer: String,
    #[serde(default)]
    pub mode: MathMode,
    #[serde(default = "yes")]
    pub strict: bool,
    #[serde(default)]
    pub macros: BTreeMap<String, String>,
}
impl Default for MathConfig {
    fn default() -> Self {
        Self {
            renderer: default_renderer(),
            font: MathFont::Tex,
            mode: MathMode::Dynamic,
            strict: true,
            macros: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CounterScope {
    Book,
    Part,
    Chapter,
    Section,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CounterConfig {
    pub scope: CounterScope,
    pub format: String,
    pub members: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumberingConfig {
    #[serde(default = "roman")]
    pub part: String,
    #[serde(default = "global_chapter")]
    pub chapter: String,
    #[serde(default)]
    pub counters: BTreeMap<String, CounterConfig>,
}

impl Default for NumberingConfig {
    fn default() -> Self {
        Self {
            part: roman(),
            chapter: global_chapter(),
            counters: BTreeMap::new(),
        }
    }
}

impl NumberingConfig {
    pub fn default_counters() -> BTreeMap<String, CounterConfig> {
        let mut map = BTreeMap::new();
        map.insert(
            "theorem".into(),
            CounterConfig {
                scope: CounterScope::Section,
                format: "{chapter}.{section}.{n}".into(),
                members: [
                    "definition",
                    "theorem",
                    "lemma",
                    "corollary",
                    "proposition",
                    "axiom",
                    "conjecture",
                    "property",
                    "identity",
                ]
                .into_iter()
                .map(String::from)
                .collect(),
            },
        );
        map.insert(
            "equation".into(),
            CounterConfig {
                scope: CounterScope::Chapter,
                format: "{chapter}.{n}".into(),
                members: vec!["equation".into()],
            },
        );
        map.insert(
            "figure".into(),
            CounterConfig {
                scope: CounterScope::Chapter,
                format: "{chapter}.{n}".into(),
                members: vec!["figure".into(), "figure-group".into()],
            },
        );
        map.insert(
            "table".into(),
            CounterConfig {
                scope: CounterScope::Chapter,
                format: "{chapter}.{n}".into(),
                members: vec!["table".into()],
            },
        );
        map.insert(
            "example".into(),
            CounterConfig {
                scope: CounterScope::Section,
                format: "{chapter}.{section}.{n}".into(),
                members: vec!["example".into(), "counterexample".into()],
            },
        );
        map.insert(
            "exercise".into(),
            CounterConfig {
                scope: CounterScope::Section,
                format: "{chapter}.{section}.{n}".into(),
                members: vec!["exercise".into()],
            },
        );
        map.insert(
            "algorithm".into(),
            CounterConfig {
                scope: CounterScope::Chapter,
                format: "{chapter}.{n}".into(),
                members: vec!["algorithm".into()],
            },
        );
        map
    }

    pub fn resolved_counters(&self) -> DiagResult<BTreeMap<String, CounterConfig>> {
        self.resolved_counters_with_envs(&BTreeMap::new())
    }

    pub fn resolved_counters_with_envs(
        &self,
        envs: &BTreeMap<String, EnvironmentConfig>,
    ) -> DiagResult<BTreeMap<String, CounterConfig>> {
        if self.part != "roman" && self.part != "arabic" {
            return Err(numbering_error(
                "numbering.part 必须为 \"roman\" 或 \"arabic\"",
            ));
        }
        if self.chapter != "global" {
            return Err(numbering_error("v1 仅支持 numbering.chapter = \"global\""));
        }
        let mut merged = Self::default_counters();
        for (name, cfg) in &self.counters {
            merged.insert(name.clone(), cfg.clone());
        }
        let mut seen_members: BTreeMap<String, String> = BTreeMap::new();
        for (name, cfg) in &merged {
            if cfg.members.is_empty() {
                return Err(numbering_error(&format!(
                    "counter {name} 的 members 不能为空"
                )));
            }
            validate_counter_format(name, cfg.scope, &cfg.format)?;
            for member in &cfg.members {
                if let Some(prev) = seen_members.insert(member.clone(), name.clone()) {
                    return Err(numbering_error(&format!(
                        "成员 {member} 在 counter {prev} 与 {name} 中重复注册"
                    )));
                }
            }
        }
        for (env_name, env_cfg) in envs {
            let existing_counter = seen_members.get(env_name).cloned();
            if let Some(target_counter) = &env_cfg.counter {
                if !merged.contains_key(target_counter) {
                    return Err(numbering_error(&format!(
                        "自定义环境 {env_name} 引用了不存在的 counter：{target_counter}"
                    )));
                }
                if let Some(prev) = &existing_counter {
                    if prev != target_counter {
                        return Err(numbering_error(&format!(
                            "自定义环境 {env_name} 在 counter {prev} 的 members 与自身 counter=\"{target_counter}\" 声明不一致"
                        )));
                    }
                } else {
                    if let Some(counter_cfg) = merged.get_mut(target_counter) {
                        counter_cfg.members.push(env_name.clone());
                    }
                    seen_members.insert(env_name.clone(), target_counter.clone());
                }
            } else if env_cfg.numbered == Some(true) && existing_counter.is_none() {
                return Err(numbering_error(&format!(
                    "自定义环境 {env_name} 启用了 numbered=true，但未指定有效 counter 或加入任何 counter.members"
                )));
            }
        }
        Ok(merged)
    }
}

fn validate_counter_format(name: &str, scope: CounterScope, format: &str) -> DiagResult<()> {
    let mut has_n = false;
    let mut has_part = false;
    let mut has_chapter = false;
    let mut has_section = false;
    let bytes = format.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                let start = i + 1;
                let Some(close) = format[start..].find('}') else {
                    return Err(numbering_error(&format!(
                        "counter {name} 的 format 花括号未闭合"
                    )));
                };
                let token = &format[start..start + close];
                match token {
                    "n" => has_n = true,
                    "part" => has_part = true,
                    "chapter" => has_chapter = true,
                    "section" => has_section = true,
                    _ => {
                        return Err(numbering_error(&format!(
                            "counter {name} 的 format 包含非法占位符 {{{token}}}"
                        )));
                    }
                }
                i = start + close + 1;
            }
            b'}' => {
                return Err(numbering_error(&format!(
                    "counter {name} 的 format 包含多余的右花括号"
                )));
            }
            _ => i += 1,
        }
    }
    if !has_n {
        return Err(numbering_error(&format!(
            "counter {name} 的 format 必须包含 {{n}}"
        )));
    }
    let scope_ok = match scope {
        CounterScope::Book => true,
        CounterScope::Part => has_part,
        CounterScope::Chapter => has_chapter,
        CounterScope::Section => has_chapter && has_section,
    };
    if !scope_ok {
        return Err(numbering_error(&format!(
            "counter {name} 的 format \"{format}\" 缺少对应 scope 所需的层级占位符"
        )));
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeConfig {
    #[serde(default = "theme")]
    pub name: String,
}
impl Default for ThemeConfig {
    fn default() -> Self {
        Self { name: theme() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookConfig {
    pub schema_version: u32,
    pub parts: Vec<Part>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub id: String,
    pub title: String,
    pub chapters: Vec<Chapter>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chapter {
    pub id: String,
    pub title: String,
    pub sections: Vec<Section>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub title: String,
    pub source: String,
}

fn config_error(file: &str, message: &str) -> Box<Diagnostic> {
    Box::new(Diagnostic::error(
        "E0002",
        message,
        Some(SourceSpan::new(file, 0, 0)),
    ))
}

fn numbering_error(message: &str) -> Box<Diagnostic> {
    Box::new(Diagnostic::error(
        "E0301",
        message,
        Some(SourceSpan::new("texel.toml", 0, 0)),
    ))
}

pub fn parse_config(text: &str) -> DiagResult<Config> {
    let value: toml::Value =
        toml::from_str(text).map_err(|_| config_error("texel.toml", "无效 TOML 配置"))?;
    let config: Config = value
        .try_into()
        .map_err(|_| config_error("texel.toml", "未知键、类型错误或缺少必填配置"))?;
    if config.schema_version != 1
        || config.project.title.trim().is_empty()
        || config.project.language.trim().is_empty()
    {
        return Err(config_error(
            "texel.toml",
            "schema_version 必须为 1，标题和语言不能为空",
        ));
    }
    if let Err(reason) = validate_rel_posix_path(&config.project.output) {
        return Err(config_error(
            "texel.toml",
            &format!("project.output 非法：{reason}"),
        ));
    }
    if config.math.renderer != "katex" && config.math.renderer != "mathjax" {
        return Err(config_error(
            "texel.toml",
            "未知 math.renderer（仅支持 katex 或 mathjax）",
        ));
    }
    if !is_supported_theme(&config.theme.name) {
        return Err(Box::new(Diagnostic::error(
            "E0001",
            format!(
                "不支持的主题：{}（内置主题：{}）",
                config.theme.name,
                BUILTIN_THEMES.join(" / ")
            ),
            Some(SourceSpan::new("texel.toml", 0, 0)),
        )));
    }
    for bib in &config.bibliography.sources {
        if let Err(reason) = validate_rel_posix_path(bib) {
            return Err(config_error(
                "texel.toml",
                &format!("bibliography.sources 路径非法（{bib}）：{reason}"),
            ));
        }
        if !bib.ends_with(".bib") {
            return Err(config_error(
                "texel.toml",
                &format!("bibliography.sources 目前仅支持 .bib 文件：{bib}"),
            ));
        }
    }
    if let Some(style) = &config.bibliography.style
        && !matches!(style.as_str(), "gb-t-7714-2015-numeric" | "apa" | "ieee")
    {
        if let Err(reason) = validate_rel_posix_path(style) {
            return Err(config_error(
                "texel.toml",
                &format!("bibliography.style 非法：{reason}"),
            ));
        }
        if !style.ends_with(".csl") {
            return Err(config_error(
                "texel.toml",
                "bibliography.style 必须为内置样式名（gb-t-7714-2015-numeric/apa/ieee）或相对 .csl 文件路径",
            ));
        }
    }
    if config
        .math
        .macros
        .keys()
        .any(|key| key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphabetic()))
    {
        return Err(config_error(
            "texel.toml",
            "宏名称必须为无反斜杠 ASCII 字母",
        ));
    }
    if config.notebook.python.trim().is_empty() {
        return Err(config_error("texel.toml", "notebook.python 不能为空"));
    }
    if config.notebook.kernel_name.is_empty()
        || !config
            .notebook
            .kernel_name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(config_error("texel.toml", "notebook.kernel_name 非法"));
    }
    if config.notebook.timeout_sec == 0 || config.notebook.total_timeout_sec == 0 {
        return Err(config_error(
            "texel.toml",
            "notebook.timeout_sec 与 total_timeout_sec 必须大于 0",
        ));
    }
    for inp in &config.notebook.inputs {
        if let Err(reason) = validate_rel_posix_path(inp) {
            return Err(config_error(
                "texel.toml",
                &format!("notebook.inputs 路径非法（{inp}）：{reason}"),
            ));
        }
    }
    if config.graph.max_local_nodes == 0 {
        return Err(config_error(
            "texel.toml",
            "graph.max_local_nodes 必须大于 0",
        ));
    }
    for (env_name, env_cfg) in &config.environments {
        if !valid_env_name(env_name) {
            return Err(config_error(
                "texel.toml",
                &format!("自定义环境名称非法（须为小写 ASCII 字母/数字/连字符）：{env_name}"),
            ));
        }
        if ENVIRONMENTS.contains(&env_name.as_str())
            || CONTAINERS.contains(&env_name.as_str())
            || RESERVED_ENV_NAMES.contains(&env_name.as_str())
        {
            return Err(config_error(
                "texel.toml",
                &format!("自定义环境名称与内置环境、容器或保留类型冲突：{env_name}"),
            ));
        }
        if env_cfg.title.trim().is_empty() {
            return Err(config_error(
                "texel.toml",
                &format!("自定义环境 {env_name} 的 title 不能为空"),
            ));
        }
        if let Some(style) = &env_cfg.style
            && !valid_env_name(style)
        {
            return Err(config_error(
                "texel.toml",
                &format!("自定义环境 {env_name} 的 style 必须为安全 CSS class token：{style}"),
            ));
        }
        for attr_name in env_cfg.attributes.keys() {
            if !valid_attr_name(attr_name) {
                return Err(config_error(
                    "texel.toml",
                    &format!("自定义环境 {env_name} 的属性名非法：{attr_name}"),
                ));
            }
            if BUILTIN_ENV_ATTRS.contains(&attr_name.as_str()) {
                return Err(config_error(
                    "texel.toml",
                    &format!("自定义环境 {env_name} 的属性名与内置属性冲突：{attr_name}"),
                ));
            }
        }
    }
    let _ = config.resolved_counters()?;
    Ok(config)
}

pub fn parse_book(text: &str) -> DiagResult<BookConfig> {
    let book: BookConfig = toml::from_str(text)
        .map_err(|_| config_error("book.toml", "未知键、无效 TOML 或缺少必填书籍配置"))?;
    validate_book(&book)?;
    Ok(book)
}
pub fn validate_book(book: &BookConfig) -> DiagResult<()> {
    if book.schema_version != 1 {
        return Err(config_error("book.toml", "schema_version 必须为 1"));
    }
    if book.parts.is_empty()
        || book
            .parts
            .iter()
            .any(|p| p.chapters.is_empty() || p.chapters.iter().any(|c| c.sections.is_empty()))
    {
        return Err(config_error("book.toml", "Part、Chapter、Section 不能为空"));
    }

    let mut ids = BTreeSet::new();
    let mut sources_lower: BTreeMap<String, String> = BTreeMap::new();
    for p in &book.parts {
        if !valid_id(&p.id) || !ids.insert(p.id.clone()) || p.title.trim().is_empty() {
            return Err(config_error("book.toml", "Part ID 无效或重复，或标题为空"));
        }
        for c in &p.chapters {
            if !valid_id(&c.id) || !ids.insert(c.id.clone()) || c.title.trim().is_empty() {
                return Err(config_error(
                    "book.toml",
                    "Chapter ID 无效或重复，或标题为空",
                ));
            }
            for s in &c.sections {
                if !valid_id(&s.id) || !ids.insert(s.id.clone()) || s.title.trim().is_empty() {
                    return Err(config_error(
                        "book.toml",
                        "Section ID 无效或重复，或标题为空",
                    ));
                }
                if let Err(reason) = validate_rel_posix_path(&s.source) {
                    return Err(config_error(
                        "book.toml",
                        &format!("section.source 路径非法：{reason}"),
                    ));
                }
                if !s.source.ends_with(".md") && !s.source.ends_with(".ipynb") {
                    return Err(config_error(
                        "book.toml",
                        "section.source 必须为 .md 或 .ipynb 文件",
                    ));
                }
                let lowered = s.source.to_lowercase();
                if let Some(prev) = sources_lower.insert(lowered, s.source.clone()) {
                    return Err(config_error(
                        "book.toml",
                        &format!("源文件路径重复或存在大小写碰撞：{prev} 与 {}", s.source),
                    ));
                }
            }
        }
    }
    Ok(())
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MathFont {
    #[default]
    Tex,
    Newcm,
}
impl MathFont {
    fn legacy(&self) -> bool {
        *self == Self::Tex
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    pub logo: Option<String>,
    pub favicon: Option<String>,
    pub banner: Option<String>,
}
/// One external link in the site owner's profile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileLink {
    pub label: String,
    pub url: String,
}
/// Site owner shown on the home page of a project or blog collection.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub bio: String,
    pub avatar: Option<String>,
    #[serde(default)]
    pub links: Vec<ProfileLink>,
}
/// Plain-text footer repeated on every v2 page.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Footer {
    pub text: String,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Publication {
    pub backlink_html: Vec<(SourceSpan, String)>,
    pub preview_html: BTreeMap<String, String>,
    pub preview_items: BTreeMap<String, crate::SearchItem>,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub authors: Vec<String>,
    pub description: String,
    pub date: Option<String>,
    pub updated: Option<String>,
    pub tags: Vec<String>,
    pub cover: Option<String>,
    pub prefix: String,
    pub article: bool,
    pub appearance: Appearance,
    /// Heading of the article group on the home page (the blog title).
    pub blog_title: String,
    pub profile: Option<Profile>,
    pub footer: Option<String>,
}
pub const BODY_PART: &str = "part-texel-body";
pub const BACK_PART: &str = "part-texel-appendices";
pub const POST_PART: &str = "part-texel-post";
