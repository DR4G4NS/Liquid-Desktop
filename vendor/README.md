# GPUI usado por Liquid

Estas cuatro distribuciones Apache-2.0 son las de **GPUI Kit 0.8.0 / gpui-pre 0.3.9**, snapshot publicado de Zed `93d7456`. Se preservan fuentes, recursos, manifiestos y licencias originales. Los parches locales cubren arrastre, presentación en X11, texto y foco accesibles, y soporte para sus pruebas. Liquid conserva el renderer y un solo receptor de arrastre por ventana. Los paquetes de XIM se comprueban por separado en el inventario de distribución. El ADR de DirectWrite documenta el tratamiento de texto bidireccional y su prueba en Windows.

Los ADR de OLE y despacho GPUI y de Wayland/XDND explican la integración y sus límites. Para comparar la copia local con los paquetes originales por SHA-256, ejecutar `python scripts/verify-gpui-patch.py` con los cuatro archivos `.crate` en la caché de Cargo. El script es de sólo lectura y falla ante un cambio fuera de la lista declarada. El `Cargo.lock` del producto selecciona las cuatro copias comprobadas; el resto de GPUI sigue fijado al registro.

El ADR de texto y foco delimita la corrección de accesibilidad en los editores. El cambio b103c7b5 conserva la preedición y el foco de XIM en X11. El ADR del lector XDND explica por qué el solicitante usa una conexión X dedicada y quién puede confirmar la oferta.

Para actualizar GPUI, volver a comprobar el contrato de entrada, el delta contra la nueva distribución, la prueba de hitboxes, las pruebas COM y los recorridos de archivo/URL entre procesos. No aplicar automáticamente el parche anterior sobre un snapshot nuevo.

`gpui-base` 0.8.0 conserva juntos los grafemas extendidos al mover el cursor, seleccionar y borrar en los campos nativos. La copia conserva la licencia original. [Origen y cambio local](gpui-base/LIQUID.md)
