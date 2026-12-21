export type UiLang = 'zh' | 'ja' | 'en';

export function swapUiLabels(doc: Document) {
  for (const name of ['text','aria-label','placeholder','title','data-copied']) {
    const attr = 'data-ui-'+name;
    doc.querySelectorAll('['+attr+']').forEach(el => {
      const next = el.getAttribute(attr)!;
      const current = name === 'text' ? el.textContent : el.getAttribute(name);
      el.setAttribute(attr,current ?? '');
      if (name === 'text') el.textContent = next;
      else el.setAttribute(name,next);
    });
  }
}

export function detectLang(): UiLang {
  if (document.documentElement.dataset.preset === 'github') return 'en';
  const raw = (document.documentElement.lang || '').toLowerCase().split(/[-_]/)[0];
  if (raw === 'zh') return 'zh';
  if (raw === 'ja') return 'ja';
  return 'en';
}

export function t(zh: string, en: string, ja?: string): string {
  const lang = detectLang();
  if (lang === 'zh') return zh;
  if (lang === 'ja') return ja ?? en;
  return en;
}

const KIND_LABELS: Record<string, [string, string, string]> = {
  part: ['部分', 'Part', '部'],
  chapter: ['章', 'Chapter', '章'],
  section: ['节', 'Section', '節'],
  equation: ['公式', 'Equation', '式'],
  figure: ['图', 'Figure', '図'],
  figure_group: ['图', 'Figure', '図'],
  table: ['表', 'Table', '表'],
  bibliography: ['参考文献', 'References', '参考文献'],
  blog: ['文章', 'Article', '記事'],
  definition: ['定义', 'Definition', '定義'],
  theorem: ['定理', 'Theorem', '定理'],
  lemma: ['引理', 'Lemma', '補題'],
  corollary: ['推论', 'Corollary', '系'],
  proposition: ['命题', 'Proposition', '命題'],
  axiom: ['公理', 'Axiom', '公理'],
  conjecture: ['猜想', 'Conjecture', '予想'],
  example: ['例', 'Example', '例'],
  counterexample: ['反例', 'Counterexample', '反例'],
  exercise: ['习题', 'Exercise', '演習'],
  remark: ['注', 'Remark', '注意'],
  property: ['性质', 'Property', '性質'],
  algorithm: ['算法', 'Algorithm', 'アルゴリズム'],
  assumption: ['假设', 'Assumption', '仮定'],
  notation: ['记号', 'Notation', '記法'],
  identity: ['恒等式', 'Identity', '恒等式'],
  proof: ['证明', 'Proof', '証明'],
  solution: ['解答', 'Solution', '解答'],
};

const RELATION_LABELS: Record<string, [string, string, string]> = {
  depends_on: ['依赖于', 'Depends on', '依存'],
  proves: ['证明了', 'Proves', '証明'],
  illustrates: ['举例说明', 'Illustrates', '例示'],
  derives_from: ['推导自', 'Derives from', '導出元'],
  generalizes: ['推广了', 'Generalizes', '一般化'],
  specializes: ['特化了', 'Specializes', '特殊化'],
  contradicts: ['反驳了', 'Contradicts', '反証'],
  related_to: ['相关于', 'Related to', '関連'],
  references: ['引用了', 'References', '参照'],
  cites: ['文献引用', 'Cites', '文献引用'],
  contains: ['包含', 'Contains', '包含'],
};

export function kindLabel(kind: string, fallback?: string): string {
  const entry = KIND_LABELS[kind];
  if (!entry) return fallback || kind;
  return t(entry[0], entry[1], entry[2]);
}

export function relationLabel(rel: string): string {
  const entry = RELATION_LABELS[rel];
  if (!entry) return rel;
  return t(entry[0], entry[1], entry[2]);
}
