# Instalación y ejecución

## Requisitos comunes

Instala Git y Rust stable con `rustup`. El proyecto usa la edición 2024 de
Rust, por lo que necesitas Rust 1.85 o superior.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Reinicia la terminal y verifica la instalación:

```bash
rustc --version
cargo --version
git --version
```

## Windows

Instala las herramientas de compilación de Visual Studio con el componente
**Desktop development with C++**. Instala Rust desde
https://rustup.rs usando `rustup-init.exe` y abre una terminal nueva.

Después, desde PowerShell:

```powershell
git clone https://github.com/verolisoft/rust_calculator.git
cd rust_calculator
cargo run
```

Para crear el ejecutable:

```powershell
cargo build --release
```

El ejecutable queda en `target\release\rust_calculator.exe`.

## macOS

Instala las herramientas de línea de comandos:

```bash
xcode-select --install
```

Después:

```bash
git clone https://github.com/verolisoft/rust_calculator.git
cd rust_calculator
cargo run
```

Para crear el ejecutable:

```bash
cargo build --release
```

El ejecutable queda en `target/release/rust_calculator`.

## Linux

Instala las dependencias de compilación necesarias:

```bash
sudo apt update
sudo apt install -y \
  build-essential \
  pkg-config \
  libgtk-3-dev \
  libxcb-render0-dev \
  libxcb-shape0-dev \
  libxcb-xfixes0-dev \
  libxkbcommon-dev \
  libssl-dev
```

Después:

```bash
git clone https://github.com/verolisoft/rust_calculator.git
cd rust_calculator
cargo run
```

Para crear el ejecutable:

```bash
cargo build --release
```

El ejecutable queda en `target/release/rust_calculator`.

## Comandos útiles

```bash
cargo check --all-targets
cargo test --all-targets
cargo build --all-targets
cargo run
cargo build --release
```

## GitHub Actions

El workflow `.github/workflows/build.yml` compila y prueba el proyecto en:

- Ubuntu
- macOS
- Windows

Se ejecuta al hacer `push` o abrir una solicitud de cambios.
