# Sistema de Monitoreo de Desastres Off-Grid (NVIDIA Jetson)

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Python](https://img.shields.io/badge/Python-3776AB?style=for-the-badge&logo=python&logoColor=white)
![NVIDIA](https://img.shields.io/badge/NVIDIA-76B900?style=for-the-badge&logo=nvidia&logoColor=white)

Este proyecto implementa un sistema de alerta temprana diseñado para funcionar en entornos **off-grid** (sin conexión a red) utilizando hardware NVIDIA Jetson ARM64. El sistema detecta desastres naturales (incendios, humo) mediante visión artificial y transmite las coordenadas críticas a largas distancias mediante tecnología **LoRa**.

## 🚀 Arquitectura del Sistema

El sistema se divide en dos componentes principales que se comunican de forma ultraeficiente:

1.  **Motor de Inferencia (Python/YOLOv8)**: Analiza el flujo de video y detecta humo o fuego. Cuando la confianza supera el 80%, envía una señal vía ZeroMQ.
2.  **Transmisor Crítico (Rust)**: Actúa como el cerebro de comunicaciones. Recibe las alertas, gestiona los tiempos de espera (cooldown) y formatea los paquetes para enviarlos por radiofrecuencia (LoRa).

## 🛠️ Características Principales

-   **Comunicación Event-Driven**: Uso de ZeroMQ (PUB/SUB) para una latencia mínima entre procesos.
-   **Transmisión LoRa Compacta**: Formato de datos optimizado para bajo ancho de banda (ej: `F,45.12,24.33,95`).
-   **Gestión de Fallos**: El núcleo en Rust maneja errores de puerto serie y desconexiones sin detener el monitoreo.
-   **Control de Spam**: Filtro de retransmisión integrado para evitar saturar la frecuencia (máximo 1 alerta por minuto).

## 📋 Requisitos de Hardware

-   NVIDIA Jetson (Orin Nano, Xavier o similar).
-   Módulo LoRa conectado vía USB (Serial Port).
-   Cámara térmica o estándar para detección.

## 📦 Instalación y Ejecución

### 1. Dependencias de Rust
Asegúrate de tener instalada la librería ZeroMQ en tu Jetson:
```bash
sudo apt-get install libzmq3-dev
```

### 2. Ejecutar el Transmisor
```bash
cargo run --release
```

### 3. Ejecutar el Detector (Python)
Asegúrate de tener `pyzmq` y `ultralytics` instalados:
```bash
pip install pyzmq ultralytics
python inference_script.py
```

## 📡 Formato de Paquetes Radio
Para maximizar el alcance, los datos se envían en CSV comprimido:
-   `F`: Fuego detectado.
-   `S`: Humo detectado.
-   Ejemplo: `F,45.12,24.33,98` (Tipo, Latitud, Longitud, Confianza).

---
Desarrollado para misiones de monitoreo ambiental y protección civil.
