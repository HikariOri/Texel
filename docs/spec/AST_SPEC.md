# Source AST
Rust 伪接口（不是实际项目代码）。保持原始位置及属性，不存编号、URL 解析结果。
```rust
struct SourceSpan { source: SourceId, cell: Option<CellId>, start: u64, end: u64 }
struct AstNode<T> { span: SourceSpan, value: T }
struct Attr { key: String, value: AttrValue, span: SourceSpan }
enum AttrValue { String(String), Bool(bool), Int(i64) }
struct Document { source: SourceId, blocks: Vec<AstNode<Block>> }
enum Block {
 Include { path: String }, // 仅记录原始相对路径，节点 span 覆盖指令行
 Paragraph(Vec<AstNode<Inline>>), Heading { level: u8, text: Vec<AstNode<Inline>>, attrs: Vec<Attr> },
 Container { kind: String, attrs: Vec<Attr>, children: Vec<AstNode<Block>> },
 DisplayMath { tex: String, attrs: Vec<Attr> }, Code { lang: String, text: String },
 Table { align: Vec<Align>, rows: Vec<Vec<Vec<AstNode<Inline>>>> },
 List { ordered: bool, start: u64, items: Vec<Vec<AstNode<Block>>> },
 Quote(Vec<AstNode<Block>>), Footnote { name: String, body: Vec<AstNode<Block>> },
 ThematicBreak, NotebookCell(CellAst), Invalid { raw: String }
}
enum Inline { Text(String), Markup(String), Code(String), Math(String), Emphasis(Vec<AstNode<Inline>>),
 Strong(Vec<AstNode<Inline>>), Strike(Vec<AstNode<Inline>>), Link(LinkAst), Image(ImageAst),
 Reference(RefAst), Citation(CiteAst), FootnoteRef(String), SoftBreak, HardBreak }
```
Span 是 half-open byte range，Notebook span 为原始 cell.source 解码后的 UTF-8 range，生成输出标记 output index；行列按 Unicode scalar 1-based 显示，LSP UTF-16 单独转换。读取时保存 line starts；不规范化 CRLF 后再丢弃映射。
SourceId 为项目相对路径；CellId 采用 Notebook cell id，缺失时以顺序生成仅构建内稳定 ID，重复 id 报错。不会回写文件。
Parser 返回 ParseResult {ast, diagnostics}，即使局部错误也构造 Invalid，后续禁止对 Invalid 注册符号。
AST 测试：中文一字符占 3 bytes；引用源范围只覆盖 @id；代码块内 ::: 保持 Code；属性引号中的 } 不关闭属性块；nested fence 正确结束。禁止把库的 arena/borrowed AST 暴露给 compiler。

## M27　嵌入容器

`embed` 沿用 `Block::Container`，保留属性和子节点的位置。编译器在语义检查阶段拒绝非空正文，区分 src 和 poster 对应的诊断范围。资源内容不进入语法树。第三方 embed 同样保留原始属性，语义阶段按提供方验证并提取 ID，不把外部链接作为本地资源路径。
