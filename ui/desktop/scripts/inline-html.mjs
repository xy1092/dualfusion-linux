import { readFileSync, writeFileSync } from "node:fs";

const js = readFileSync(new URL("../dist/bundle.js", import.meta.url), "utf8");
const safeJs = js.replace(/<\/script>/gi, "<\\/script>");
const html = `<!doctype html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width,initial-scale=1" />
  <title>DualFusion</title>
  <style>html,body,#root{margin:0;padding:0;width:100%;height:100%;background:#11141c;color:#f5f3f0;overflow:hidden;font-family:Inter,"Noto Sans CJK SC","Microsoft YaHei",system-ui,-apple-system,sans-serif;-webkit-font-smoothing:antialiased;}</style>
</head>
<body>
  <div id="root"></div>
  <script>${safeJs}</script>
</body>
</html>
`;
writeFileSync(new URL("../dist/index.html", import.meta.url), html, "utf8");
console.log(`inlined dist/index.html (${Math.round(Buffer.byteLength(html) / 1024)} KB)`);
