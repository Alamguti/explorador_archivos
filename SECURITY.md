# Política de seguridad

## Versiones soportadas

| Versión | Soporte |
| ------- | ------- |
| 0.1.x   | ✅      |

## Reportar una vulnerabilidad

**No abras un issue público** para problemas de seguridad.

Usa la pestaña **Security → Report a vulnerability** del repositorio
(GitHub Security Advisories) para abrir un aviso privado:

<https://github.com/Alamguti/explorador_archivos/security/advisories/new>

Incluye, si es posible:

- Descripción del problema y su impacto.
- Pasos para reproducirlo.
- Versión de la aplicación y sistema operativo.
- Cualquier prueba de concepto o captura relevante.

Objetivo de respuesta inicial: **7 días**. Si el aviso se acepta, se coordinará
la corrección y la publicación del aviso público contigo.

## Alcance

Este proyecto realiza operaciones sobre el sistema de archivos, por lo que son
especialmente relevantes:

- Extracción de archivos ZIP (por ejemplo, *zip-slip* o rutas absolutas).
- Manejo de rutas y nombres de archivo.
- Operaciones de copia, movimiento, renombrado y borrado.
- Lectura de contenido para las vistas previas.

## Buenas prácticas para usuarios

- Descarga los binarios únicamente desde la sección **Releases** de este repositorio.
- Verifica el SHA-256 publicado junto a cada release antes de ejecutar el binario.
- Haz copia de seguridad de los datos importantes antes de usar herramientas que
  mueven o eliminan archivos.
