use crate::tr;
use crate::{
    BUILTIN_ENV_ATTRS, CONTAINERS, DiagResult, Diagnostic, ENVIRONMENTS, PROVABLE_ENVIRONMENTS,
    RESERVED_ENV_NAMES, SourceSpan, default_numbered, env_label, valid_attr_name, valid_env_name,
    valid_id, validate_rel_posix_path,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Effective settings for one work. Use [`parse_config`] for v1 project text.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Runtime v2 work information added by the compiler and skipped by serde.
    #[serde(skip)]
    pub publication: Option<Publication>,
    /// Configuration schema version.
    pub schema_version: u32,
    /// Project identity and output location.
    pub project: ProjectConfig,
    /// Formula rendering defaults.
    #[serde(default)]
    pub math: MathConfig,
    /// Structural numbering and object counters.
    #[serde(default)]
    pub numbering: NumberingConfig,
    /// Reference sources and formatting.
    #[serde(default)]
    pub bibliography: BibliographyConfig,
    /// Notebook execution and presentation defaults.
    #[serde(default)]
    pub notebook: NotebookConfig,
    /// Reader style selection.
    #[serde(default)]
    pub theme: ThemeConfig,
    /// Table presentation defaults.
    #[serde(default)]
    pub table: TableConfig,
    /// Local graph limits.
    #[serde(default)]
    pub graph: GraphConfig,
    /// Custom environments keyed by their fence names.
    #[serde(default)]
    pub environments: BTreeMap<String, EnvironmentConfig>,
}

fn default_max_local_nodes() -> usize {
    300
}

/// Limits for neighborhood exploration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphConfig {
    /// Maximum nodes in a local graph query.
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

/// Scalar kinds accepted in custom environment attributes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomAttrType {
    /// Text value.
    String,
    /// True or false.
    Bool,
    /// Signed integer.
    Int,
}

/// One attribute declaration in an environment schema.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomAttrConfig {
    /// Expected value kind, serialized as `type`.
    #[serde(rename = "type")]
    pub attr_type: CustomAttrType,
    /// Whether authors must supply the attribute.
    #[serde(default)]
    pub required: bool,
}

/// A user-defined semantic environment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnvironmentConfig {
    /// Display name supplied by the author.
    pub title: String,
    /// Explicit numbering override, otherwise inferred from counter membership.
    #[serde(default)]
    pub numbered: Option<bool>,
    /// Shared counter name, if specified.
    #[serde(default)]
    pub counter: Option<String>,
    /// Style name, defaulting to the environment name.
    #[serde(default)]
    pub style: Option<String>,
    /// Additional accepted attributes by key.
    #[serde(default)]
    pub attributes: BTreeMap<String, CustomAttrConfig>,
}

impl EnvironmentConfig {
    /// Use the explicit flag if present, otherwise infer numbering from a named counter
    /// or membership in a counter's list (`in_counter_members`).
    pub fn resolved_numbered(&self, in_counter_members: bool) -> bool {
        self.numbered
            .unwrap_or(self.counter.is_some() || in_counter_members)
    }

    /// Return the declared style, falling back to the supplied environment `name`.
    pub fn resolved_style<'a>(&'a self, name: &'a str) -> &'a str {
        self.style.as_deref().unwrap_or(name)
    }
}

impl Config {
    /// All v2 books publish one page per chapter. Appendices remain independent.
    pub fn chapter_page(&self, part_id: &str) -> bool {
        part_id != BACK_PART
            && self
                .publication
                .as_ref()
                .is_some_and(|p| !p.is_single_page())
    }

    /// Work-relative page path, without an object or section fragment.
    pub fn section_page_path(&self, part: &str, chapter: &str, section: &str) -> String {
        if self.chapter_page(part) {
            format!("chapters/{chapter}.html")
        } else if self
            .publication
            .as_ref()
            .is_some_and(|p| p.is_single_page())
        {
            "index.html".into()
        } else {
            format!("pages/{section}.html")
        }
    }

    /// Resolve the effective counters including custom environments.
    ///
    /// # Errors
    /// Returns `E0301` for inconsistent membership or invalid numbering settings.
    pub fn resolved_counters(&self) -> DiagResult<BTreeMap<String, CounterConfig>> {
        self.numbering
            .resolved_counters_with_envs(&self.environments)
    }

    /// Determine the numbering default for `env` before block-level overrides.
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

    /// Return a custom title or the built-in Chinese (`zh`) or English label for `env`.
    pub fn env_display_label<'a>(&'a self, env: &'a str, zh: bool) -> &'a str {
        if let Some(cfg) = self.environments.get(env) {
            return cfg.title.as_str();
        }
        env_label(env, zh)
    }

    /// Return the style for `env`, defaulting to its name.
    pub fn env_style<'a>(&'a self, env: &'a str) -> &'a str {
        if let Some(cfg) = self.environments.get(env) {
            return cfg.resolved_style(env);
        }
        env
    }

    /// Check whether `env` can be the target of a proof's `of` attribute.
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

/// Defaults for notebook cells. Execution also requires an explicit request and trust.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotebookConfig {
    /// Interpreter used to start the worker.
    #[serde(default = "default_python")]
    pub python: String,
    /// Jupyter kernelspec name.
    #[serde(default = "default_kernel_name")]
    pub kernel_name: String,
    /// Per-cell timeout in seconds.
    #[serde(default = "default_timeout_sec")]
    pub timeout_sec: u64,
    /// Overall worker timeout in seconds.
    #[serde(default = "default_total_timeout_sec")]
    pub total_timeout_sec: u64,
    /// Show cell source by default.
    #[serde(default = "yes")]
    pub echo: bool,
    /// Include stored or executed outputs.
    #[serde(default = "yes")]
    pub output: bool,
    /// Evaluate eligible cells when execution is authorized.
    #[serde(default = "yes")]
    pub eval: bool,
    /// Display warning text.
    #[serde(default = "yes")]
    pub warning: bool,
    /// Allow reuse of successful executions.
    #[serde(default = "yes")]
    pub cache: bool,
    /// Declared input paths contributing to cache invalidation.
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

/// Unit in which citations are processed together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BibliographyScope {
    /// Share a bibliography across chapters.
    #[default]
    Book,
    /// Process references independently per chapter.
    Chapter,
}

/// Sources and style for bibliographic citations.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BibliographyConfig {
    /// Bibliography file paths in lookup order.
    #[serde(default)]
    pub sources: Vec<String>,
    /// Style selection, or `None` for the built-in default.
    #[serde(default)]
    pub style: Option<String>,
    /// Scope for collecting entries and numbering citations.
    #[serde(default)]
    pub scope: BibliographyScope,
}

/// Shared project metadata and default output directory.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    /// Reader-facing project title.
    pub title: String,
    /// Language tag used for reader labels.
    #[serde(default = "language")]
    pub language: String,
    /// Project-relative destination directory.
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
/// Accepted built-in theme names.
pub const BUILTIN_THEMES: &[&str] = &["default"];

/// Check an exact, case-sensitive theme name against [`BUILTIN_THEMES`].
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

/// When to typeset TeX expressions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MathMode {
    /// Defer typesetting to the reader's browser.
    #[default]
    Dynamic,
    /// Run the local math worker at build time. Static KaTeX still uses CDN assets.
    Static,
}

impl MathMode {
    /// Return the lowercase configuration spelling of this mode.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dynamic => "dynamic",
            Self::Static => "static",
        }
    }
}

/// Formula settings independent of equation numbering.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MathConfig {
    /// MathJax font family.
    #[serde(default, skip_serializing_if = "MathFont::legacy")]
    pub font: MathFont,
    /// Renderer name, `katex` or `mathjax`.
    #[serde(default = "default_renderer")]
    pub renderer: String,
    /// Browser or build-time typesetting.
    #[serde(default)]
    pub mode: MathMode,
    /// Strictness setting for KaTeX.
    #[serde(default = "yes")]
    pub strict: bool,
    /// Macro definitions keyed without a leading backslash.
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

/// Boundary at which a sequence restarts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CounterScope {
    /// Use one sequence for the work.
    Book,
    /// Restart in each part.
    Part,
    /// Restart in each chapter.
    Chapter,
    /// Restart in each section.
    Section,
}

/// A named sequence shared by one or more object kinds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CounterConfig {
    /// Boundary that resets the count.
    pub scope: CounterScope,
    /// Display template containing the counter value and optional structural components.
    pub format: String,
    /// Object kinds that advance this sequence.
    pub members: Vec<String>,
}

/// Structural numbering policy and named counter overrides.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumberingConfig {
    /// Part label format, `roman` or `arabic`.
    #[serde(default = "roman")]
    pub part: String,
    /// Chapter sequence policy, currently `global`.
    #[serde(default = "global_chapter")]
    pub chapter: String,
    /// Counters replacing or extending the built-in definitions by name.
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
    /// Build the default counter definitions before work-specific overrides.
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

    /// Merge overrides with built-in counters without registering custom environments.
    ///
    /// # Errors
    /// Returns `E0301` for invalid numbering, formats or member assignments.
    pub fn resolved_counters(&self) -> DiagResult<BTreeMap<String, CounterConfig>> {
        self.resolved_counters_with_envs(&BTreeMap::new())
    }

    /// Merge counters by name, validate their formats and register the custom `envs`.
    ///
    /// # Errors
    /// Returns `E0301` on invalid policies, missing counters or conflicting memberships.
    pub fn resolved_counters_with_envs(
        &self,
        envs: &BTreeMap<String, EnvironmentConfig>,
    ) -> DiagResult<BTreeMap<String, CounterConfig>> {
        if self.part != "roman" && self.part != "arabic" {
            return Err(numbering_error(tr!(
                "numbering.part 必须为 \"roman\" 或 \"arabic\"",
                "numbering.part must be \"roman\" or \"arabic\"",
                "numbering.part は \"roman\" または \"arabic\" にしてください"
            )));
        }
        if self.chapter != "global" {
            return Err(numbering_error(tr!(
                "v1 仅支持 numbering.chapter = \"global\"",
                "v1 only supports numbering.chapter = \"global\"",
                "v1 で使用できるのは numbering.chapter = \"global\" のみです"
            )));
        }
        let mut merged = Self::default_counters();
        for (name, cfg) in &self.counters {
            merged.insert(name.clone(), cfg.clone());
        }
        let mut seen_members: BTreeMap<String, String> = BTreeMap::new();
        for (name, cfg) in &merged {
            if cfg.members.is_empty() {
                return Err(numbering_error(&tr!(
                    format,
                    "counter {name} 的 members 不能为空",
                    "Counter {name} requires at least one member",
                    "カウンター {name} の members は空にできません"
                )));
            }
            validate_counter_format(name, cfg.scope, &cfg.format)?;
            for member in &cfg.members {
                if let Some(prev) = seen_members.insert(member.clone(), name.clone()) {
                    return Err(numbering_error(&tr!(
                        format,
                        "成员 {member} 在 counter {prev} 与 {name} 中重复注册",
                        "Member {member} is registered in both {prev} and {name}",
                        "メンバー {member} が {prev} と {name} の両方に登録されています"
                    )));
                }
            }
        }
        for (env_name, env_cfg) in envs {
            let existing_counter = seen_members.get(env_name).cloned();
            if let Some(target_counter) = &env_cfg.counter {
                if !merged.contains_key(target_counter) {
                    return Err(numbering_error(&tr!(
                        format,
                        "自定义环境 {env_name} 引用了不存在的 counter：{target_counter}",
                        "Custom environment {env_name} refers to an undefined counter {target_counter}",
                        "カスタム環境 {env_name} が未定義のカウンター {target_counter} を参照しています"
                    )));
                }
                if let Some(prev) = &existing_counter {
                    if prev != target_counter {
                        return Err(numbering_error(&tr!(
                            format,
                            "自定义环境 {env_name} 在 counter {prev} 的 members 与自身 counter=\"{target_counter}\" 声明不一致",
                            "Custom environment {env_name} belongs to {prev} but declares counter=\"{target_counter}\"",
                            "カスタム環境 {env_name} は {prev} に属していますが、counter=\"{target_counter}\" と宣言されています"
                        )));
                    }
                } else {
                    if let Some(counter_cfg) = merged.get_mut(target_counter) {
                        counter_cfg.members.push(env_name.clone());
                    }
                    seen_members.insert(env_name.clone(), target_counter.clone());
                }
            } else if env_cfg.numbered == Some(true) && existing_counter.is_none() {
                return Err(numbering_error(&tr!(
                    format,
                    "自定义环境 {env_name} 启用了 numbered=true，但未指定有效 counter 或加入任何 counter.members",
                    "Custom environment {env_name} has numbered=true. Specify a valid counter or add it to counter.members.",
                    "カスタム環境 {env_name} に numbered=true が設定されています。有効な counter を指定するか counter.members に追加してください"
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
                    return Err(numbering_error(&tr!(
                        format,
                        "counter {name} 的 format 花括号未闭合",
                        "Unclosed brace in the format for counter {name}",
                        "カウンター {name} の format に閉じていない波括弧があります"
                    )));
                };
                let token = &format[start..start + close];
                match token {
                    "n" => has_n = true,
                    "part" => has_part = true,
                    "chapter" => has_chapter = true,
                    "section" => has_section = true,
                    _ => {
                        return Err(numbering_error(&tr!(
                            format,
                            "counter {name} 的 format 包含非法占位符 {{{token}}}",
                            "Invalid placeholder {{{token}}} in the format for counter {name}",
                            "カウンター {name} の format に無効なプレースホルダー {{{token}}} があります"
                        )));
                    }
                }
                i = start + close + 1;
            }
            b'}' => {
                return Err(numbering_error(&tr!(
                    format,
                    "counter {name} 的 format 包含多余的右花括号",
                    "Extra closing brace in the format for counter {name}",
                    "カウンター {name} の format に余分な閉じ波括弧があります"
                )));
            }
            _ => i += 1,
        }
    }
    if !has_n {
        return Err(numbering_error(&tr!(
            format,
            "counter {name} 的 format 必须包含 {{n}}",
            "The format for counter {name} must contain {{n}}",
            "カウンター {name} の format には {{n}} が必要です"
        )));
    }
    let scope_ok = match scope {
        CounterScope::Book => true,
        CounterScope::Part => has_part,
        CounterScope::Chapter => has_chapter,
        CounterScope::Section => has_chapter && has_section,
    };
    if !scope_ok {
        return Err(numbering_error(&tr!(
            format,
            "counter {name} 的 format \"{format}\" 缺少对应 scope 所需的层级占位符",
            "Counter {name} format \"{format}\" lacks a hierarchy placeholder required by its scope",
            "カウンター {name} の format \"{format}\" に scope が要求する階層のプレースホルダーがありません"
        )));
    }
    Ok(())
}

/// Visual style of the generated reader.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeConfig {
    /// One of the names in [`BUILTIN_THEMES`].
    #[serde(default = "theme")]
    pub name: String,
}
impl Default for ThemeConfig {
    fn default() -> Self {
        Self { name: theme() }
    }
}

/// Visual border style for rendered tables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TableStyle {
    /// Academic three-line (booktabs) table with top, bottom, and header rules and no vertical lines.
    #[default]
    #[serde(rename = "three-line")]
    ThreeLine,
    /// Standard full-grid bordered table with subtle header shading.
    #[serde(rename = "normal")]
    Normal,
}

impl TableStyle {
    /// Canonical list of supported table style names for diagnostics.
    pub const VALID_NAMES: &'static str = "three-line, normal";

    /// Parse an exact table style name (`three-line` or `normal`).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "three-line" => Some(Self::ThreeLine),
            "normal" => Some(Self::Normal),
            _ => None,
        }
    }

    /// Return the canonical lowercase configuration and attribute spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ThreeLine => "three-line",
            Self::Normal => "normal",
        }
    }
}

/// Table presentation defaults for a project or work.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableConfig {
    /// Default visual style applied to tables without a per-table override.
    #[serde(default)]
    pub style: TableStyle,
}

/// Ordered structure used for a single book. See [`parse_book`] for v1 input.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookConfig {
    /// Book manifest schema version.
    pub schema_version: u32,
    /// Parts in reading order.
    pub parts: Vec<Part>,
}
/// One division of the book outline.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// Unique structural identifier.
    pub id: String,
    /// Heading for this division.
    pub title: String,
    /// Chapters belonging to this part.
    pub chapters: Vec<Chapter>,
}
/// A chapter in the book outline.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chapter {
    /// Unique chapter identifier.
    pub id: String,
    /// Chapter heading.
    pub title: String,
    /// Optional chapter-level tags (v2 books).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Sections in reading order.
    pub sections: Vec<Section>,
}
/// A section declaration before reading its source.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    /// Unique section identifier.
    pub id: String,
    /// Section heading.
    pub title: String,
    /// Relative Markdown or notebook path.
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

/// Parse and validate a v1 `texel.toml` string, applying defaults without reading files.
/// Use the compiler entry point to load v2 publication manifests.
///
/// # Errors
/// Returns a diagnostic for malformed TOML, invalid settings or inconsistent counters.
///
/// ```
/// use texel_core::parse_config;
/// let text = "schema_version = 1\n[project]\ntitle = \"Calculus\"";
/// let config = parse_config(text).unwrap();
/// assert_eq!(config.project.output, "dist/html");
/// assert_eq!(parse_config("unknown = true").unwrap_err().code, "E0002");
/// ```
pub fn parse_config(text: &str) -> DiagResult<Config> {
    let value: toml::Value = toml::from_str(text).map_err(|_| {
        config_error(
            "texel.toml",
            tr!(
                "无效 TOML 配置",
                "Invalid TOML configuration",
                "無効な TOML 設定です"
            ),
        )
    })?;
    let bad_table_style = value
        .get("table")
        .and_then(toml::Value::as_table)
        .and_then(|t| t.get("style"))
        .and_then(toml::Value::as_str)
        .filter(|s| TableStyle::parse(s).is_none())
        .map(str::to_owned);
    let config: Config = value.try_into().map_err(|_| {
        if let Some(style) = &bad_table_style {
            return config_error(
                "texel.toml",
                &tr!(
                    format,
                    "未知 table.style：{style}（仅支持 {}）",
                    "Unknown table.style {style} (supported: {})",
                    "未知の table.style {style} です（対応値：{}）",
                    TableStyle::VALID_NAMES
                ),
            );
        }
        config_error(
            "texel.toml",
            tr!(
                "未知键、类型错误或缺少必填配置",
                "Unknown key, wrong type or missing required setting",
                "未知のキー、型の誤り、または必須設定の不足があります"
            ),
        )
    })?;
    if config.schema_version != 1
        || config.project.title.trim().is_empty()
        || config.project.language.trim().is_empty()
    {
        return Err(config_error(
            "texel.toml",
            tr!(
                "schema_version 必须为 1，标题和语言不能为空",
                "schema_version must be 1 and title and language must be nonempty",
                "schema_version は 1 にし、title と language に空でない値を指定してください"
            ),
        ));
    }
    if let Err(reason) = validate_rel_posix_path(&config.project.output) {
        return Err(config_error(
            "texel.toml",
            &tr!(
                format,
                "project.output 非法：{reason}",
                "Invalid project.output ({reason})",
                "project.output が無効です（{reason}）"
            ),
        ));
    }
    if config.math.renderer != "katex" && config.math.renderer != "mathjax" {
        return Err(config_error(
            "texel.toml",
            tr!(
                "未知 math.renderer（仅支持 katex 或 mathjax）",
                "Unknown math.renderer. Use katex or mathjax.",
                "未知の math.renderer です。katex または mathjax を指定してください"
            ),
        ));
    }
    if !is_supported_theme(&config.theme.name) {
        return Err(Box::new(Diagnostic::error(
            "E0001",
            tr!(
                format,
                "不支持的主题：{}（内置主题：{}）",
                "Unsupported theme {} (built-in themes include {})",
                "未対応のテーマ {} です（組み込みテーマは {}）",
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
                &tr!(
                    format,
                    "bibliography.sources 路径非法（{bib}）：{reason}",
                    "Invalid bibliography.sources path {bib} ({reason})",
                    "bibliography.sources のパス {bib} が無効です（{reason}）"
                ),
            ));
        }
        if !bib.ends_with(".bib") {
            return Err(config_error(
                "texel.toml",
                &tr!(
                    format,
                    "bibliography.sources 目前仅支持 .bib 文件：{bib}",
                    "bibliography.sources only supports .bib files ({bib})",
                    "bibliography.sources では .bib ファイルのみ使用できます（{bib}）"
                ),
            ));
        }
    }
    if let Some(style) = &config.bibliography.style
        && !matches!(style.as_str(), "gb-t-7714-2015-numeric" | "apa" | "ieee")
    {
        if let Err(reason) = validate_rel_posix_path(style) {
            return Err(config_error(
                "texel.toml",
                &tr!(
                    format,
                    "bibliography.style 非法：{reason}",
                    "Invalid bibliography.style ({reason})",
                    "bibliography.style が無効です（{reason}）"
                ),
            ));
        }
        if !style.ends_with(".csl") {
            return Err(config_error(
                "texel.toml",
                tr!(
                    "bibliography.style 必须为内置样式名（gb-t-7714-2015-numeric/apa/ieee）或相对 .csl 文件路径",
                    "Use a built-in bibliography.style (gb-t-7714-2015-numeric/apa/ieee) or a relative .csl path",
                    "bibliography.style には組み込みスタイル（gb-t-7714-2015-numeric/apa/ieee）または .csl の相対パスを指定してください"
                ),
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
            tr!(
                "宏名称必须为无反斜杠 ASCII 字母",
                "Macro names must contain only ASCII letters without a backslash",
                "マクロ名にはバックスラッシュを付けず、ASCII 英字のみを使用してください"
            ),
        ));
    }
    if config.notebook.python.trim().is_empty() {
        return Err(config_error(
            "texel.toml",
            tr!(
                "notebook.python 不能为空",
                "notebook.python cannot be empty",
                "notebook.python は空にできません"
            ),
        ));
    }
    if config.notebook.kernel_name.is_empty()
        || !config
            .notebook
            .kernel_name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(config_error(
            "texel.toml",
            tr!(
                "notebook.kernel_name 非法",
                "Invalid notebook.kernel_name",
                "notebook.kernel_name が無効です"
            ),
        ));
    }
    if config.notebook.timeout_sec == 0 || config.notebook.total_timeout_sec == 0 {
        return Err(config_error(
            "texel.toml",
            tr!(
                "notebook.timeout_sec 与 total_timeout_sec 必须大于 0",
                "notebook.timeout_sec and total_timeout_sec must be positive",
                "notebook.timeout_sec と total_timeout_sec は 0 より大きくしてください"
            ),
        ));
    }
    for inp in &config.notebook.inputs {
        if let Err(reason) = validate_rel_posix_path(inp) {
            return Err(config_error(
                "texel.toml",
                &tr!(
                    format,
                    "notebook.inputs 路径非法（{inp}）：{reason}",
                    "Invalid notebook.inputs path {inp} ({reason})",
                    "notebook.inputs のパス {inp} が無効です（{reason}）"
                ),
            ));
        }
    }
    if config.graph.max_local_nodes == 0 {
        return Err(config_error(
            "texel.toml",
            tr!(
                "graph.max_local_nodes 必须大于 0",
                "graph.max_local_nodes must be positive",
                "graph.max_local_nodes は 0 より大きくしてください"
            ),
        ));
    }
    for (env_name, env_cfg) in &config.environments {
        if !valid_env_name(env_name) {
            return Err(config_error(
                "texel.toml",
                &tr!(
                    format,
                    "自定义环境名称非法（须为小写 ASCII 字母/数字/连字符）：{env_name}",
                    "Invalid custom environment name {env_name}. Use lowercase ASCII letters, digits and hyphens.",
                    "カスタム環境名 {env_name} が無効です。ASCII 小文字、数字、ハイフンを使用してください"
                ),
            ));
        }
        if ENVIRONMENTS.contains(&env_name.as_str())
            || CONTAINERS.contains(&env_name.as_str())
            || RESERVED_ENV_NAMES.contains(&env_name.as_str())
        {
            return Err(config_error(
                "texel.toml",
                &tr!(
                    format,
                    "自定义环境名称与内置环境、容器或保留类型冲突：{env_name}",
                    "Custom environment {env_name} conflicts with a built-in environment, container or reserved type",
                    "カスタム環境 {env_name} は組み込み環境、コンテナ、予約型のいずれかと競合しています"
                ),
            ));
        }
        if env_cfg.title.trim().is_empty() {
            return Err(config_error(
                "texel.toml",
                &tr!(
                    format,
                    "自定义环境 {env_name} 的 title 不能为空",
                    "Custom environment {env_name} requires a nonempty title",
                    "カスタム環境 {env_name} の title は空にできません"
                ),
            ));
        }
        if let Some(style) = &env_cfg.style
            && !valid_env_name(style)
        {
            return Err(config_error(
                "texel.toml",
                &tr!(
                    format,
                    "自定义环境 {env_name} 的 style 必须为安全 CSS class token：{style}",
                    "Custom environment {env_name} requires a safe CSS class name for style ({style})",
                    "カスタム環境 {env_name} の style には安全な CSS クラス名が必要です（{style}）"
                ),
            ));
        }
        for attr_name in env_cfg.attributes.keys() {
            if !valid_attr_name(attr_name) {
                return Err(config_error(
                    "texel.toml",
                    &tr!(
                        format,
                        "自定义环境 {env_name} 的属性名非法：{attr_name}",
                        "Invalid attribute name {attr_name} in custom environment {env_name}",
                        "カスタム環境 {env_name} の属性名 {attr_name} が無効です"
                    ),
                ));
            }
            if BUILTIN_ENV_ATTRS.contains(&attr_name.as_str()) {
                return Err(config_error(
                    "texel.toml",
                    &tr!(
                        format,
                        "自定义环境 {env_name} 的属性名与内置属性冲突：{attr_name}",
                        "Attribute {attr_name} in custom environment {env_name} conflicts with a built-in attribute",
                        "カスタム環境 {env_name} の属性 {attr_name} が組み込み属性と競合しています"
                    ),
                ));
            }
        }
    }
    let _ = config.resolved_counters()?;
    Ok(config)
}

/// Parse v1 `book.toml` text and check the resulting outline with [`validate_book`].
///
/// # Errors
/// Returns `E0002` on malformed TOML, unexpected fields or an invalid outline.
pub fn parse_book(text: &str) -> DiagResult<BookConfig> {
    let book: BookConfig = toml::from_str(text).map_err(|_| {
        config_error(
            "book.toml",
            tr!(
                "未知键、无效 TOML 或缺少必填书籍配置",
                "Unknown key, invalid TOML or missing required book setting",
                "未知のキー、無効な TOML、または書籍の必須設定の不足があります"
            ),
        )
    })?;
    if book
        .parts
        .iter()
        .flat_map(|p| &p.chapters)
        .any(|c| !c.tags.is_empty())
    {
        return Err(config_error(
            "book.toml",
            tr!(
                "章节 tags 仅支持 schema_version = 2",
                "Chapter tags require schema_version = 2",
                "章の tags は schema_version = 2 でのみ利用できます"
            ),
        ));
    }
    validate_book(&book)?;
    Ok(book)
}
/// Check a v1 outline without opening the referenced files.
///
/// # Errors
/// Returns `E0002` for invalid structure, IDs, titles or conflicting source paths.
pub fn validate_book(book: &BookConfig) -> DiagResult<()> {
    if book.schema_version != 1 {
        return Err(config_error(
            "book.toml",
            tr!(
                "schema_version 必须为 1",
                "schema_version must be 1",
                "schema_version は 1 にしてください"
            ),
        ));
    }
    if book.parts.is_empty()
        || book
            .parts
            .iter()
            .any(|p| p.chapters.is_empty() || p.chapters.iter().any(|c| c.sections.is_empty()))
    {
        return Err(config_error(
            "book.toml",
            tr!(
                "Part、Chapter、Section 不能为空",
                "Part, Chapter and Section lists cannot be empty",
                "Part、Chapter、Section のリストは空にできません"
            ),
        ));
    }

    let mut ids = BTreeSet::new();
    let mut sources_lower: BTreeMap<String, String> = BTreeMap::new();
    for p in &book.parts {
        if !valid_id(&p.id) || !ids.insert(p.id.clone()) || p.title.trim().is_empty() {
            return Err(config_error(
                "book.toml",
                tr!(
                    "Part ID 无效或重复，或标题为空",
                    "Invalid or duplicate part ID, or empty title",
                    "部の ID が無効か重複しているか、タイトルが空です"
                ),
            ));
        }
        for c in &p.chapters {
            if !valid_id(&c.id) || !ids.insert(c.id.clone()) || c.title.trim().is_empty() {
                return Err(config_error(
                    "book.toml",
                    tr!(
                        "Chapter ID 无效或重复，或标题为空",
                        "Invalid or duplicate chapter ID, or empty title",
                        "章の ID が無効か重複しているか、タイトルが空です"
                    ),
                ));
            }
            for s in &c.sections {
                if !valid_id(&s.id) || !ids.insert(s.id.clone()) || s.title.trim().is_empty() {
                    return Err(config_error(
                        "book.toml",
                        tr!(
                            "Section ID 无效或重复，或标题为空",
                            "Invalid or duplicate section ID, or empty title",
                            "節の ID が無効か重複しているか、タイトルが空です"
                        ),
                    ));
                }
                if let Err(reason) = validate_rel_posix_path(&s.source) {
                    return Err(config_error(
                        "book.toml",
                        &tr!(
                            format,
                            "section.source 路径非法：{reason}",
                            "Invalid section.source path ({reason})",
                            "section.source のパスが無効です（{reason}）"
                        ),
                    ));
                }
                if !s.source.ends_with(".md") && !s.source.ends_with(".ipynb") {
                    return Err(config_error(
                        "book.toml",
                        tr!(
                            "section.source 必须为 .md 或 .ipynb 文件",
                            "section.source must point to a .md or .ipynb file",
                            "section.source には .md または .ipynb ファイルを指定してください"
                        ),
                    ));
                }
                let lowered = s.source.to_lowercase();
                if let Some(prev) = sources_lower.insert(lowered, s.source.clone()) {
                    return Err(config_error(
                        "book.toml",
                        &tr!(
                            format,
                            "源文件路径重复或存在大小写碰撞：{prev} 与 {}",
                            "Duplicate or case-conflicting source paths {prev} and {}",
                            "ソースパス {prev} と {} は同一か、大文字と小文字のみが異なります",
                            s.source
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}
/// MathJax font choice.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MathFont {
    /// Classic TeX font.
    #[default]
    Tex,
    /// New Computer Modern.
    Newcm,
}
impl MathFont {
    fn legacy(&self) -> bool {
        *self == Self::Tex
    }
}
/// Optional artwork for a v2 publication.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    /// Logo image location.
    pub logo: Option<String>,
    /// Browser icon location.
    pub favicon: Option<String>,
    /// Banner image location.
    pub banner: Option<String>,
}
/// One external link in the site owner's profile.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileLink {
    /// Visible link text.
    pub label: String,
    /// External destination.
    pub url: String,
}
/// Site owner shown on the home page of a project or blog collection.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// Public display name.
    pub name: String,
    /// Short biography.
    #[serde(default)]
    pub bio: String,
    /// Optional portrait image location.
    pub avatar: Option<String>,
    /// External links in display order.
    #[serde(default)]
    pub links: Vec<ProfileLink>,
}
/// Plain-text footer repeated on every v2 page.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Footer {
    /// Escaped as text when rendered.
    pub text: String,
}
/// Optional Markdown "About" page configured on a v2 site or blog root.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AboutConfig {
    /// Project-relative POSIX path to the Markdown source file.
    pub path: String,
    /// Optional page and navigation title; defaults to a localized label.
    pub title: Option<String>,
}
/// One explicit navigation entry in `[[nav]]`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NavItem {
    /// Visible link label.
    pub label: String,
    /// Site-relative path, fragment (`#id`), or external URL (`https://`, `http://`, `mailto:`).
    pub href: String,
}
/// Aggregate work counts displayed in collection sidebars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SiteStats {
    /// Published books in the site.
    pub books: usize,
    /// Published blog articles in the site.
    pub articles: usize,
    /// Distinct tags across published works and tagged chapters.
    pub tags: usize,
}
/// Summary of a book chapter declaring its own tags.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TaggedChapter {
    /// Chapter symbol ID (matches `chapters/<id>.html`).
    pub id: String,
    /// Chapter display heading.
    pub title: String,
    /// Resolved chapter display number when numbered.
    pub number: Option<String>,
    /// Normalized tags declared directly on this chapter.
    pub tags: Vec<String>,
}
/// Runtime context for rendering one v2 work and its links to other works.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Publication {
    /// Preview snippets for backlink source ranges.
    pub backlink_html: Vec<(SourceSpan, String)>,
    /// Rendered previews by target ID.
    pub preview_html: BTreeMap<String, String>,
    /// Search metadata for preview targets.
    pub preview_items: BTreeMap<String, crate::SearchItem>,
    /// Work ID used for qualified references.
    pub id: String,
    /// Display title.
    pub title: String,
    /// Secondary title, empty when omitted.
    pub subtitle: String,
    /// Credited authors in display order.
    pub authors: Vec<String>,
    /// Summary for work listings.
    pub description: String,
    /// First publication date when given.
    pub date: Option<String>,
    /// Last update date when given.
    pub updated: Option<String>,
    /// Author-supplied tags.
    pub tags: Vec<String>,
    /// Optional cover image location.
    pub cover: Option<String>,
    /// Work directory relative to the publication root.
    pub prefix: String,
    /// True for a blog article.
    pub article: bool,
    /// True for the compiled site `[about]` page.
    pub about: bool,
    /// True when the site publishes an `[about]` page.
    pub has_about: bool,
    /// Site title shown in top-bar branding for subpages and `[about]`.
    pub site_title: String,
    /// Navigation label for the `[about]` page.
    pub about_title: String,
    /// True when the site publishes at least one book.
    pub has_books: bool,
    /// True when the site publishes at least one blog article.
    pub has_articles: bool,
    /// True when a site-wide (`tags/index.html`) or standalone book (`tags.html`) tags page is published.
    pub has_tags: bool,
    /// Book chapters declaring chapter-level tags.
    pub tagged_chapters: Vec<TaggedChapter>,
    /// Explicit top-bar navigation entries from `[[nav]]` when configured.
    pub nav: Vec<NavItem>,
    /// Deterministic CJK + Latin word count computed during compilation.
    pub word_count: Option<usize>,
    /// Deterministic estimated reading time in minutes.
    pub reading_minutes: Option<usize>,
    /// Resolved site artwork.
    pub appearance: Appearance,
    /// Heading of the article group on the home page (the blog title).
    pub blog_title: String,
    /// Owner information for a collection home page and article sidebars.
    pub profile: Option<Profile>,
    /// Aggregate site counts when rendered as part of a collection.
    pub site_stats: Option<SiteStats>,
    /// Optional plain-text footer.
    pub footer: Option<String>,
}
impl Publication {
    /// True for single-page works rendered directly at `<prefix>index.html` (blog articles and `[about]`).
    pub fn is_single_page(&self) -> bool {
        self.article || self.about
    }
}
/// Synthetic part containing the chapters of a flat v2 book.
pub const BODY_PART: &str = "part-texel-body";
/// Synthetic part containing independently paginated appendices.
pub const BACK_PART: &str = "part-texel-appendices";
/// Synthetic part wrapping a blog article.
pub const POST_PART: &str = "part-texel-post";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_style_defaults_and_validates() {
        let default_cfg = parse_config("schema_version = 1\n[project]\ntitle = \"T\"\n").unwrap();
        assert_eq!(default_cfg.table.style, TableStyle::ThreeLine);

        let normal_cfg = parse_config(
            "schema_version = 1\n[project]\ntitle = \"T\"\n[table]\nstyle = \"normal\"\n",
        )
        .unwrap();
        assert_eq!(normal_cfg.table.style, TableStyle::Normal);

        let three_cfg = parse_config(
            "schema_version = 1\n[project]\ntitle = \"T\"\n[table]\nstyle = \"three-line\"\n",
        )
        .unwrap();
        assert_eq!(three_cfg.table.style, TableStyle::ThreeLine);

        let err = parse_config(
            "schema_version = 1\n[project]\ntitle = \"T\"\n[table]\nstyle = \"fancy\"\n",
        )
        .unwrap_err();
        assert_eq!(err.code, "E0002");
        assert!(err.message.contains("three-line"), "{}", err.message);
    }
}
