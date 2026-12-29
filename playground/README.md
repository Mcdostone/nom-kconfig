# Playground

A static page to see how `nom-kconfig` parses a piece of Kconfig. The parser is compiled to WebAssembly.

```bash
rustup target add wasm32-unknown-unknown
cd playground/web
npm install
npm run dev
```

- `wasm`: the bindings around the parser, compiled once per combination of features.
- `web`: the page.

The page is deployed on GitHub Pages when `main` is updated.
