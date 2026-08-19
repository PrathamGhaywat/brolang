# Brolang documentation site

This `sites/` folder is the Brolang documentation site: a small, dependency-free
static site you can open directly in a browser or host anywhere.

## Pages

| Page          | Content                                             |
|---------------|-----------------------------------------------------|
| `index.html`  | landing page, install instructions, architecture    |
| `syntax.html` | full language reference: statements, keywords, ops  |
| `builtins.html` | the standard library, all of it actually works    |
| `examples.html` | runnable programs from hello to maximum brainrot  |
| `errors.html` | parse/runtime errors, technically useful + online   |

## Usage

There is no build step and no dependencies. Open `index.html` in a browser, or
serve the folder:

```sh
python3 -m http.server 8000 --directory sites
# http://localhost:8000
```

## Style

All styling lives in `style.css` (dark theme, system fonts, zero CDNs).
Keep the nav consistent across pages if you add new ones.