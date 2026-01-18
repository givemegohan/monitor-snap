# monitor-snap

**Windows 用モニター特化スクリーンショット取得ツール**

複数モニターを使いながら、サブ画面のスクリーンショットを素早く取得したい。そんなニーズに応えるために作成しました。

## 用途
- 画面共有中にサブモニターの内容を即座に保存したい
- 動画を全画面で視聴しつつ、その内容を保存したい

## 特徴

- **モニター特化** - 複数モニター環境で任意のモニターを選択可能
- **ホットキー対応** - デフォルト F9、または自由に設定可能
- **ホットキー学習モード** - キーを学習して自動で検出
- **柔軟な CLI** - コマンドラインオプションで細かく制御

## インストール

### リリース版をダウンロード

[Releases](https://github.com/givemegohan/monitor-snap/releases) から最新のリリースをダウンロード。

### ソースからビルド

```bash
git clone https://github.com/givemegohan/monitor-snap.git
cd monitor-snap
cargo build --release
```

出力ファイル: `target/release/monitor-snap.exe`

## 使用方法

コマンドラインオプションを使って様々な動作を指定できます。よく使うオプションを付けたショートカットを作成すると便利です。

### シンプルな使い方（デフォルト F9）

```bash
monitor-snap
```

プログラムが起動し、`F9` キーの入力を待ちます。

### モニターを指定

```bash
monitor-snap --monitor 0  # プライマリモニター
monitor-snap --monitor 1  # セカンダリモニター
```

指定したモニターのスクリーンショットを取得します。

### ホットキーを学習

```bash
monitor-snap --learn-hotkey
```

キー入力を待ち、押されたキーの組み合わせをホットキーとして登録します。

### 直接ホットキー指定

```bash
monitor-snap --hotkey "Shift + F10"
monitor-snap --hotkey "Ctrl + Alt + C"
```

指定したキーの組み合わせをホットキーとして使用します。

### PNGとして保存する

```bash
monitor-snap --save "C:/savedirectory/prefix_"
```

クリップボードへのコピーに加えて、指定したディレクトリに PNG ファイルとして保存します。プレフィックスも指定可能です。

### 複合オプション

```bash
monitor-snap --monitor 0 --hotkey "Ctrl + F12" --save "C:/screenshots/snap_"
```

## ライセンス

MIT License