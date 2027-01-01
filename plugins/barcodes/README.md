# Halogen Barcodes

Show, scan and print barcodes and QR codes in your [Halogen](https://halogenhq.dev) panel.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/barcodes/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/barcodes/cover-light.webp" alt="A sheet of product labels in the panel, each with a name and a barcode, beside the choice of paper and copies">
</picture>

- A field that takes a code from a hand scanner or the keyboard, and checks its digits.
- The code as a picture in a list and on the record's page.
- A Scan button in the top bar that opens the record of a code.
- The camera of a phone or a computer as a scanner, if you turn it on.
- A sheet of labels for the selected records, on Avery paper, a roll or a size of your own.
- EAN-13, EAN-8, UPC-A, UPC-E, ITF-14, Code 128, Code 39, QR Code and Data Matrix.

The browser draws and reads the codes. The plugin sends nothing anywhere else.

## Install

| Laravel | Command | Setup |
|---|---|---|
| Rust | `cargo add halogen-barcodes` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-barcodes/go` | [Guide](go/README.md) |
| PHP | `composer require halogen/barcodes` | [Guide](php/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/barcodes`](https://github.com/halogenhq/halogen/tree/main/plugins/barcodes) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-barcodes` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE). The codes are drawn by [bwip-js](https://github.com/metafloor/bwip-js), and the camera reads them with [barcode-detector](https://github.com/Sec-ant/barcode-detector) and [zxing-wasm](https://github.com/Sec-ant/zxing-wasm), all under the MIT license, over [zxing-cpp](https://github.com/zxing-cpp/zxing-cpp), under Apache 2.0. Each package carries the licenses in `dist/licenses.md`, `dist/bwip-js-licenses.txt` and `dist/zxing-cpp-license.txt`.
