# Parche local de xim-ctext 0.3.0

Fuente crates.io SHA-256 `2ac61a7062c40f3c37b6e82eeeef835d5cc7824b632a72784a89b3963c33284c`.
La licencia MIT procede del [commit original de xim-rs](https://github.com/Riey/xim-rs/blob/65f77e44524ba487285a63aac4080faf2c05b4ed/LICENSE).

El módulo `decode` limita entrada y salida y procesa cambios explícitos GL/GR.
Las tablas `gb2312.u16le`, `euc_jp.u16le` y `euc_kr.u16le` se regeneran con
`python3 spikes/native-x11-ime/charsets.py` desde el checkout. Sus 94×94 celdas
por tabla ocupan 53.016 bytes en total. Cada `u16` representa un escalar BMP
y cero representa una celda sin asignar. El generador usa los códecs de CPython
para GB 2312, la parte JIS X 0208 de EUC-JP y el repertorio coreano. Para el designador C de X11 se usa KS C 5601-1987 (las celdas del euro y de la marca registrada siguen vacías y el relleno U+3164 ocupa una celda). El oráculo Xlib contrastó 17.672 combinaciones GL/GR y 8.224 celdas asignadas. Se conservan las condiciones de
[CPython](CHARSET-LICENSE.txt) y el [oráculo independiente Xlib](../../spikes/native-x11-ime/check-cells.c).
La verificación queda en [ADR0066](../../docs/adr/0066-preedit-xim-en-x11.md).
