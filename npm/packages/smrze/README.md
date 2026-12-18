# smrze

Transcribe audio or video with speaker labels. Use Node.js 18 or later and keep optional dependencies enabled.

```sh
npx smrze ./meeting.mp4
```

For repeated use, install the command globally.

```sh
npm install -g smrze
smrze ./meeting.mp4
smrze ./meeting.mp4 --output meeting.txt
smrze ./meeting.mp4 --no-timestamps
smrze ./meeting.mp4 --mode word --format json
```

| System  | Hardware and runtime       |
| ------- | -------------------------- |
| macOS   | Apple Silicon, Core ML     |
| Linux   | x86_64, glibc, NVIDIA CUDA |
| Windows | x86_64, NVIDIA CUDA        |

npm selects the native binary for your system. No install script is required.

The Linux binary is built on Ubuntu 24.04. Older systems can lack the required glibc symbols. On Windows, install the [Microsoft Visual C++ Redistributable for x64](https://aka.ms/vs/17/release/vc_redist.x64.exe) if Windows reports a missing Visual C++ runtime.
