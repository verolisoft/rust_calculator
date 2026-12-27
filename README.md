# Rust Calculator

Calculadora de escritorio escrita en Rust 2024 con `eframe` y `egui`.

## Características

- Operaciones básicas con precedencia matemática.
- Expresión visible encima del resultado.
- Botones de borrar, limpiar, porcentaje y cambio de signo.
- Interfaz responsive con temas claro y oscuro.
- Icono propio para la ventana y el dock/tarea.
- Compatible con Windows, macOS y Linux.
- Compilación automática en GitHub Actions para las tres plataformas.

## Requisitos

- Git.
- Rust stable 1.85 o superior, instalado con `rustup`.
- Herramientas de compilación del sistema operativo.

Consulta [la guía de instalación](doc/installation.md) para preparar
Windows, macOS o Linux.

## Instalación rápida

```bash
git clone https://github.com/verolisoft/rust_calculator.git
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

## Arquitectura

- `src/main.rs`: configuración de la ventana nativa y punto de entrada.
- `src/calculator`: acciones, operaciones y evaluación de expresiones.
- `src/models`: estado de la calculadora.
- `src/interface`: tema, layout y componentes gráficos.
- `src/tests.rs`: pruebas del punto de entrada.
- `assets/icon.png`: icono incluido en la aplicación.

## Documentación

- [Instalación por sistema operativo](doc/installation.md)
- [Workflow de compilación](.github/workflows/build.yml)
