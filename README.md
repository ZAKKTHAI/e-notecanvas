# e-equation MVP

LaTeXを入力して、白背景の数式画像（PNG / SVG）として保存するRust + eguiアプリです。

## 必要な外部コマンド

Arch Linux / CachyOS:

```bash
sudo pacman -S texlive-basic texlive-latexextra texlive-science dvisvgm
```

`latex` と `dvisvgm` がPATH上に必要です。

## 起動

```bash
cargo run
```

## MVP機能

- LaTeXソース入力
- 入力停止後の自動プレビュー更新
- 白背景・黒文字の数式表示
- PNG / SVGエクスポート

数式は `amsmath` と `amssymb` を読み込んだLaTeX文書として処理します。
