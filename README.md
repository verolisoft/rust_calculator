# Rust Calculator

Calculadora de escritorio escrita en Rust con `eframe` y `egui`.

## Características

- Operaciones básicas con precedencia matemática.
- Expresión visible encima del resultado.
- Botones de borrar, limpiar, porcentaje y cambio de signo.
- Interfaz responsive con temas claro y oscuro.
- Icono propio para la ventana y el dock/tarea.
- Compatible con Windows, macOS y Linux.

## Requisitos

- Rust stable instalado con `rustup`.
- Herramientas de compilación del sistema operativo.

Consulta [la guía de instalación](doc/installation.md) para preparar
Windows, macOS o Linux.

## Instalación rápida

```bash
git clone <URL_DEL_REPOSITORIO>
cd rust_calculator
cargo build
```

## Ejecutar

```bash
cargo run
```

Para generar el ejecutable optimizado:

```bash
cargo build --release
```

El archivo se encuentra en `target/release/rust_calculator` en Linux y
macOS, o `target\release\rust_calculator.exe` en Windows.

## Validación

```bash
cargo check --all-targets
cargo test --all-targets
```

## Documentación

- [Instalación por sistema operativo](doc/installation.md)
