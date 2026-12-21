# Paper · Texel Theme API v2

这是一个可以独立打包的 ESM 布局示例。在此目录运行 `npm pack`，在已安装 texel 的站点中安装生成的 tgz。站点显式导入主题。

```ts
import { defineConfig } from 'texel';
import paper from '@example/texel-theme-paper';

export default defineConfig({ theme: paper.configure({ measure: 64 }) });
```

正文行宽为 45–90 ch，默认 68。首页读取公开文章，文案按页面语言回退到英文。示例使用手写 Standard Schema v1，同步校验，未引入额外运行依赖。
