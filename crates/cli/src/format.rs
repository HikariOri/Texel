use clap::Args;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use texel_compiler::fs_safe::{check_root_dir, read_safe_utf8, resolve_no_symlink};
use texel_core::{DiagResult, Diagnostic, SourceFile, tr};

#[derive(Debug, Args)]
pub struct FormatArgs {
    /// Markdown file relative to the project root
    file: String,
    /// Project root
    #[arg(long, default_value = ".", value_name = "PATH")]
    project: PathBuf,
    /// Exit with status 1 if spacing would change
    #[arg(long, conflicts_with = "write")]
    check: bool,
    /// Replace this file after validation instead of printing the result
    #[arg(long)]
    write: bool,
}

pub fn run(args: FormatArgs) -> ExitCode {
    match execute(args) {
        Ok(status) => status,
        Err(d) => {
            super::print_diagnostic(&d);
            ExitCode::from(if d.code.starts_with("E00") { 2 } else { 1 })
        }
    }
}

fn io_error() -> Box<Diagnostic> {
    Box::new(Diagnostic::error(
        "E0003",
        tr!(
            "无法安全写入排版结果，请检查文件与权限",
            "Cannot safely write formatted output. Check the file and permissions.",
            "整形結果を書き込めません。ファイルと権限を確認してください"
        ),
        None,
    ))
}

fn execute(args: FormatArgs) -> DiagResult<ExitCode> {
    let root = check_root_dir(&args.project)?;
    let file = args.file.as_str();
    if !file.ends_with(".md") {
        return Err(Box::new(Diagnostic::error(
            "E0002",
            tr!(
                "请指定项目内的 .md 文件",
                "Specify a .md file inside the project",
                "プロジェクト内の .md ファイルを指定してください"
            ),
            None,
        )));
    }
    let source = SourceFile::new(file, read_safe_utf8(&root, &root, file)?);
    let config = match fs::symlink_metadata(root.join("texel.toml")) {
        Ok(_) => Some(read_safe_utf8(&root, &root, "texel.toml")?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => return Err(io_error()),
    };
    let result = texel_compiler::format_markdown(&source, config.as_deref())?;
    if args.check {
        if source.text != result {
            eprintln!(
                "{}",
                tr!(
                    format,
                    "需要排版：{file}",
                    "Needs formatting: {file}",
                    "整形が必要です（{file}）"
                )
            );
            return Ok(ExitCode::FAILURE);
        }
    } else if args.write {
        if source.text != result {
            replace(&root, &source, &result)?;
        }
    } else {
        std::io::stdout()
            .lock()
            .write_all(result.as_bytes())
            .map_err(|_| io_error())?;
    }
    Ok(ExitCode::SUCCESS)
}

fn replace(root: &Path, source: &SourceFile, result: &str) -> DiagResult<()> {
    let path = resolve_no_symlink(root, &source.id)?;
    let permissions = fs::symlink_metadata(&path)
        .map_err(|_| io_error())?
        .permissions();
    if permissions.readonly() {
        return Err(io_error());
    }
    let tmp = path.with_file_name(format!(".texel-format-{}.tmp", std::process::id()));
    let mut out = fs::File::create_new(&tmp).map_err(|_| io_error())?;
    let save = || -> DiagResult<()> {
        out.set_permissions(permissions).map_err(|_| io_error())?;
        out.write_all(result.as_bytes())
            .and_then(|_| out.sync_all())
            .map_err(|_| io_error())?;
        drop(out);
        if read_safe_utf8(root, root, &source.id)? != source.text {
            return Err(io_error());
        }
        fs::rename(&tmp, &path).map_err(|_| io_error())
    };
    let status = save();
    if status.is_err() {
        let _ = fs::remove_file(tmp);
    }
    status
}
