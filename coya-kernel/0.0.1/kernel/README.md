\# 🔨 ЦОЯ — Центральное Операционное Ядро



\[!\[CI](https://github.com/matvei2013nov-code/Coya-kernel/actions/workflows/ci.yml/badge.svg)](https://github.com/matvei2013nov-code/Coya-kernel/actions)

\[!\[License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

\[!\[Rust Version](https://img.shields.io/badge/rust-nightly-orange.svg)](https://www.rust-lang.org)



\*\*ЦОЯ\*\* (Центральное Операционное Ядро) — это production-ready экзоядро нового поколения, написанное на Rust.



\## 🎯 Ключевые особенности



\- \*\*Экзоядерная архитектура\*\* — ядро (\~8 МБ) управляет только безопасностью и ресурсами

\- \*\*Capability-based security\*\* — модель прав доступа с криптографической верификацией

\- \*\*Zero-Copy IPC\*\* — межпроцессное взаимодействие без копирования данных

\- \*\*Многоархитектурность\*\* — x86\_64, AArch64, RISC-V из коробки

\- \*\*SMP поддержка\*\* — многопроцессорность с lock-free структурами

\- \*\*Парсер манифеста start.po\*\* — валидация схемы ОС



\## 🚀 Быстрый старт



\### Сборка



```bash

git clone https://github.com/matvei2013nov-code/Coya-kernel.git

cd Coya-kernel

cargo build --release --target x86\_64-unknown-none

