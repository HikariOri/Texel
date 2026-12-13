//! Checks for TeX commands that conflict with Texel's numbering and references.
//! The configured renderer typesets formulas during the build or in the browser.
use texel_core::tr;

const FORBIDDEN_COMMANDS: &[&str] = &[
    "label", "tag", "ref", "eqref", "pageref", "autoref", "cref", "Cref", "vref",
];

const FORBIDDEN_ENVS: &[&str] = &[
    "equation",
    "align",
    "gather",
    "multline",
    "flalign",
    "alignat",
    "eqnarray",
    "subequations",
];

/// Check a TeX body for conflicts with compiler-managed numbering and references.
/// Successful validation leaves typesetting checks to the selected renderer.
///
/// # Errors
/// Returns a message for empty input, forbidden commands or auto-numbering environments.
///
/// ```
/// use texel_parser::tex::validate_tex;
/// assert!(validate_tex("x^2").is_ok());
/// assert!(validate_tex(r"x^2 \label{eq-x}").is_err());
/// ```
pub fn validate_tex(tex: &str) -> Result<(), String> {
    if tex.trim().is_empty() {
        return Err(tr!(
            "数学公式不能为空",
            "Math expressions cannot be empty",
            "数式は空にできません"
        )
        .into());
    }
    let bytes = tex.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'\\' => {
                i += 1;
                if i >= bytes.len() {
                    break;
                }
                if !bytes[i].is_ascii_alphabetic() {
                    // Escaped symbol such as `\\`, `\%`, `\|`, `\,`.
                    i += 1;
                    continue;
                }
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let cmd = &tex[start..i];
                if FORBIDDEN_COMMANDS.contains(&cmd) {
                    return Err(tr!(
                        format,
                        "禁止在数学公式中使用 TeX 命令 \\{cmd}，请使用 Texel 属性与引用语法",
                        "TeX command \\{cmd} is forbidden in math. Use Texel attributes and references.",
                        "数式に TeX コマンド \\{cmd} は使えません。Texel の属性と参照を使用してください"
                    ));
                }
                if cmd == "begin" {
                    let mut j = i;
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if bytes.get(j) == Some(&b'{') {
                        j += 1;
                        let env_start = j;
                        while j < bytes.len() && bytes[j] != b'}' {
                            j += 1;
                        }
                        if j < bytes.len() {
                            let env_name = tex[env_start..j].trim();
                            if FORBIDDEN_ENVS.contains(&env_name) {
                                return Err(tr!(
                                    format,
                                    "禁止在数学公式中使用自动编号环境 \\begin{{{env_name}}}，请改用 aligned/cases/matrix 等",
                                    "Auto-numbered environment \\begin{{{env_name}}} is forbidden in math. Use aligned, cases or matrix.",
                                    "数式に自動採番環境 \\begin{{{env_name}}} は使えません。aligned、cases、matrix などを使用してください"
                                ));
                            }
                        }
                    }
                }
            }
            _ => i += 1,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_tex;

    #[test]
    fn allows_common_math_and_rejects_tex_numbering() {
        assert!(validate_tex(r"\int_a^b f(x)\,dx = F(b) - F(a)").is_ok());
        assert!(validate_tex(r"\begin{aligned} a &= b \\ c &= d \end{aligned}").is_ok());
        assert!(validate_tex(r"a \\ label").is_ok());
        assert!(validate_tex(r"x^2 % \label{ignored}").is_ok());
        assert!(validate_tex("").is_err());
        assert!(validate_tex(r"x = 1 \label{eq1}").is_err());
        assert!(validate_tex(r"x = 1 \tag{1}").is_err());
        assert!(validate_tex(r"\eqref{eq1}").is_err());
        assert!(validate_tex(r"\begin{equation}x=1\end{equation}").is_err());
        assert!(validate_tex(r"\begin{align}a&=b\end{align}").is_err());
    }
}
