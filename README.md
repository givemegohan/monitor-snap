# monitor-snap

**Monitor-focused screenshot tool for Windows**

When working with multiple monitors, you often need to quickly capture screenshots from a secondary display. This tool is designed to meet that need.

## Use Cases

- Save secondary monitor content instantly while screen sharing
- Capture video content while watching in fullscreen

## Features

- **Monitor-focused** - Select any monitor in multi-monitor environments
- **Hotkey support** - Default F9, or configure your own key combination
- **Hotkey learning mode** - Learn a key automatically by pressing it
- **Flexible CLI** - Fine-grained control via command-line options

## Installation

### Download Release

Download the latest release from [Releases](https://github.com/givemegohan/monitor-snap/releases).

### Build from Source

```bash
git clone https://github.com/givemegohan/monitor-snap.git
cd monitor-snap
cargo build --release
```

Output file: `target/release/monitor-snap.exe`

## Usage

You can specify various behaviors using command-line options. It's convenient to create shortcuts with frequently used options.

### Simple Usage (Default F9)

```bash
monitor-snap
```

The program starts and waits for the `F9` key to be pressed.

### Specify a Monitor

```bash
monitor-snap --monitor 0  # Primary monitor
monitor-snap --monitor 1  # Secondary monitor
```

Captures a screenshot from the specified monitor.

### Learn a Hotkey

```bash
monitor-snap --learn-hotkey
```

Waits for a key press and registers the key combination as a hotkey.

### Specify Hotkey Directly

```bash
monitor-snap --hotkey "Shift + F10"
monitor-snap --hotkey "Ctrl + Alt + C"
```

Uses the specified key combination as a hotkey.

### Save as PNG

```bash
monitor-snap --save "C:/savedirectory/prefix_"
```

In addition to copying to the clipboard, saves the screenshot as a PNG file in the specified directory with an optional prefix.

### Combine Options

```bash
monitor-snap --monitor 0 --hotkey "Ctrl + F12" --save "C:/screenshots/snap_"
```

## License

MIT License
