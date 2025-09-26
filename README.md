# Conversor de bases CLI

Una herramienta de línea de comandos en Rust que convierte números entre diferentes bases numéricas en tiempo real.

## Características

- **Conversión en tiempo real**: Las conversiones se actualizan con cada tecla presionada
- **Múltiples formatos de entrada**:
  - Números decimales: `123`
  - Números binarios: `0b1010`
  - Números hexadecimales: `0xFF`
- **Soporte para números negativos**: Usa el prefijo `-` para mostrar:
  - Representación decimal negativa
  - Complemento a dos en binario (64 bits)
  - Representación hexadecimal del complemento a dos
- **Interfaz colorizada**: Diferentes colores para cada base numérica
- **Controles simples**:
  - Escribe para ingresar números
  - `Backspace` para borrar
  - `ESC` para salir

## Uso

```bash
cargo run
```

## Capturas de pantalla
![1](./screenshots/1.png)
![2](./screenshots/2.png)
![3](./screenshots/3.png)
![4](./screenshots/4.png)
