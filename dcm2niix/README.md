# dcm2niix Binaries

This directory contains platform-specific dcm2niix binaries for embedding into the dicom2nii CLI.

## Directory Structure

```
dcm2niix/
├── dcm2niix_win/
│   └── dcm2niix.exe    # Windows x86_64 binary
├── dcm2niix_lnx/
│   └── dcm2niix        # Linux x86_64 binary
└── dcm2niix_mac/
    └── dcm2niix        # macOS universal binary (x86_64 + arm64)
```

## Downloading dcm2niix

Download the latest release from: https://github.com/rordenlab/dcm2niix/releases

### Windows
1. Download `dcm2niix_win.zip`
2. Extract `dcm2niix.exe` to `dcm2niix_win/`

### Linux
1. Download `dcm2niix_lnx.zip`
2. Extract `dcm2niix` to `dcm2niix_lnx/`
3. Ensure it's executable: `chmod +x dcm2niix_lnx/dcm2niix`

### macOS
1. Download `dcm2niix_mac.zip`
2. Extract `dcm2niix` to `dcm2niix_mac/`
3. Ensure it's executable: `chmod +x dcm2niix_mac/dcm2niix`

## Building with Embedded Binary

Once the binaries are in place, build with the `embed-dcm2niix` feature:

```bash
cargo build --release --features embed-dcm2niix
```

## License

dcm2niix is released under the BSD 2-Clause License.
See https://github.com/rordenlab/dcm2niix for details.
