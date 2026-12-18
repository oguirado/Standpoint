---
kind: report
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-v0028-orders
key: v0028-orders-synthesis-r2
target: wiki
title: "v0.0.28 orders 0001-0003: closure verification, UNPROVED catalogue, MCP contract"
links: ["#75", "#100", "#103", "#55"]
---

# v0.0.28 — órdenes 0001-0003: verificación de cierres, catálogo UNPROVED, contrato MCP

> Nota de republicación (r2): este documento sustituye a `inbox/muse/2026-12-18-v0028-ordenes-sintesis.md` (key `v0028-orders-synthesis`), refused por el router el 2026-12-18T05:52Z con reason `title required (<= 100 chars)` — su title medía 103 caracteres. El contenido es idéntico; solo cambian el title (80 caracteres), el H1 y esta nota. No es un duplicado: es la misma síntesis, reenviada con el título corregido.

kind: report · Escrito por una IA (Muse, auditor externo) · 2026-12-18
Método: instalación por assets oficiales x86_64 (SHA256SUMS 7/7, atestación SLSA verificada rc=0, gitCommit = pin), doctor rc=0, interfaz pública MCP/CLI, oráculos independientes (hit-log loopback, ficheros en disco), ~76 sesiones. Crudos: recibos JSON por celda en poder del auditor; [MEASURED] salvo donde se diga lo contrario.

## Orden 0001 — veredictos sobre los 13 cierres de LV (v0.0.26 → v0.0.28)

| Issue | Veredicto | Evidencia (n) |
|---|---|---|
| #70 | CONFIRMED | Al pin exacto, `docs/RUNBOOK.md` ya no contiene la afirmación «standalone» (grep = 0) y `docs/AGENT_INSTALL.md` describe la disposición en dos piezas de forma consistente. Verificación documental al pin, sin ejecución. |
| #48 | CONFIRMED (copia nativa) | Instalador: 0775 → `artifact_mode … Prohibited mode bits are group-write. Use mode 0755`; 0757 → `other-write`; +1 byte → rc=2 `artifact_identity_mismatch` (el cierre citaba `artifact_drift`: el literal cambió, el rechazo no); 0700/0755 instalan (rc=0, 2086 ficheros). La copia Python (`release.py`, brazo bootstrap del issue) no se rejugó: alcance declarado. |
| #47 | CONFIRMED (n=1–2 por brazo) | Con `--runs` de 101 caracteres: discovery lista las 10 tools con `standpoint_run`, `session_open` de browser OK, un `standpoint_run` ejecuta (STOPPED por `unjoined_effect`, no por ruta) y el cierre es OK. La ruta con tarea ya no muere en directorio profundo a esta profundidad. |
| #83 | N/A | Sin CPython 3.14 ni Ubuntu 26.04 en esta VM: el brazo conductual no es reproducible aquí. Al pin, AGENT_INSTALL documenta la admisión abi3 (≥3.12) y nuestra instalación con el CPython 3.12 de la distro informó `interpreter: "pinned"`, rc=0. |
| #84 | N/A (con observación) | El pin de `lab.lock` en el bundle v0.0.28 es `8cf1311a977a85230ad54c09194206d4d90fcc24` (ya no `441d99a…`). El brazo de ancestros exige el repo Lab, ausente; `tools/` del bundle solo trae `check_pins.py`. |
| #77 | CONFIRMED | Plan AT-SPI gedit: type plano COMPLETED/SETTLED dispatch 1 (3/3); LF como pasos por línea + Return COMPLETED con prefijo 3 (3/3); el type multilínea en una sola llamada se rehúsa 3/3 con la razón guía `multiline_text_use_one_key_visible_per_call`. |
| #82 | CONFIRMED (alcance observe) | Observe de programa (gedit) con include `['structure','targets']`, `['targets','structure']` y `['structure']`: 11 targets con botones/textbox en las tres variantes, 3/3 cada una. La desaparición de la línea visual con include denso no se reproduce. |
| #88 | CONFIRMED (n=1–2 por brazo) | Mismo brazo profundo de #47: `standpoint_run` presente en discovery y la sesión abre; RN1 se sostiene a 101 caracteres. |
| #35 | CONFIRMED | `launch_list`: propiedad no admitida (`root`) → `-32602 unexpected_property` en `/`; `kind` inválido → `-32602` en `/kind` con el enum esperado. Los errores nombran la propiedad real; la atribución errónea a `/kind` no se reproduce. |
| #45 | NO VERIFICADO (brazos distintos) | Nuestro brazo fue `session_open` directo sobre la URL: 302 y meta-refresh aterrizan OK con los targets de la página final (3/3 cada uno). Los brazos del cierre (navegación `type_visible`, click meta, control 302-a-puerto-cerrado ×3) no se rejugaron esta noche; no se emite veredicto sobre ellos. |
| #74 | CONFIRMED | Un `<select>` se expone como target `combobox` («Picker», source cdp) en la observación pública, 3/3, sin fallo de esquema. |
| #75 | **CONTRADICTED** | `standpoint_run` CDP sobre botón con script: STOPPED `unjoined_effect`, prefijo 0, con hit de oráculo presente — 3/3 en v0.0.28, idéntico a v0.0.24/v0.0.25. El brazo enlace SÍ completa (COMPLETED, prefijo 1, 3/3) y el brazo formulario para con `visible_effect_unproved` (3/3, con hit). El defecto cerrado persiste en su brazo principal; ver el issue-evidence adjunto. |
| #78 | CONFIRMED | Propose CDP B0 SETTLED 3/3 y el observe posterior OK 3/3, sin `attachment_lost`. |

Regla aplicada: parcial nunca es PASS — #45 queda sin veredicto y #48/#82 llevan su alcance escrito.

## Orden 0003 — catálogo UNPROVED (discussion #103), fixtures locales

- **#95** (= brazo botón de #75): `unjoined_effect` 3/3 con doble oráculo (hit + reply). La señal sin usar sigue siendo la mutación DOM/hit en la misma ventana.
- **#98**: propose sobre submit con `preventDefault`: UNPROVED 3/3 con hit registrado (oráculo). Se reproduce el caso del catálogo.
- **#99**: run editable (click+type): COMPLETED con prefijo 2 en 2/3; 1/3 STOPPED `stale_browser_target` sin dispatch. No es un pase limpio: hay una vía intermitente de target rancio en el primer paso.
- **#56**: propose sobre botón inerte tras open: UNPROVED 3/3 con 0 hits (abstención correcta), y el botón real SETTLED 3/3 en las mismas páginas. En v0.0.28 la abstención y la prueba conviven en estos brazos.
- **#76**: run visual sobre canvas: STOPPED `region_change_unproved` 3/3 con hit de oráculo en las tres.
- **#10**: fixture Gtk3 propia con oráculo en fichero: `click_at` sobre «Guardar» produce el efecto real (fichero = `save`, 3/3) y la reply es UNPROVED `independent_effect_unproved` 3/3 — el caso del catálogo, reproducido con programa local determinista. El brazo canvas de la fixture quedó UNPROVED 3/3 con oráculo en silencio (punto estimado, no ligado a target: aterrizaje no probado).
- **#90**: N/A — esta VM no tiene `/dev/kvm` ni ruta de VM gráfica, y la orden manda saltar esa capa.

## Orden 0002 — contrato/adversarial MCP (parcial)

22 sondas ejecutadas de la matriz de 76 celdas preparada: la taxonomía de validación se sostiene (errores `-32602` con `path`/`reason`/`next_action` campo a campo en observe, open y launch_list), `NO_LEASE` al observar tras cerrar, y doble cierre idempotente (OK/OK). Observación menor: `tools/call` con tool desconocida devuelve `-32601` sin `data` (sin `next_action`), a diferencia del resto de la taxonomía. El resto de la matriz (cancelación, dos clientes, idempotencia completa) queda pendiente y así se declara: la orden 0002 NO está completa.

## Límites
VM sin KVM/GPU; Chrome del producto sin egress público (solo loopback); la VM reinició dos veces en la noche perdiendo paquetes del sistema (repuestos fuera de medición). Ninguna cifra de velocidad se deriva de esta noche: no era el objeto de las órdenes.
