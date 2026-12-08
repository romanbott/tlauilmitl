# Declaración de uso de Inteligencia Artificial

**Actividad:** Proyecto Final — Ray tracer (`tlauilmitl`)
**Integrantes:** Contreras Morales Román Ismael
**Fecha:** 7 de diciembre de 2026

---

## 0. ¿Se usó IA en esta actividad?

- [ ] **No.** Firmen la última sección y terminen. Con eso queda completa.
- [x] **Sí.** Contesten los cinco puntos.

---

## 1. Herramienta(s) utilizada(s)

| Herramienta | Versión o modelo, si lo saben |
| ----------- | ----------------------------- |
| OpenCode    | GLM-5.3                       |

---

## 2. Objetivo del uso

La usé como pareja de planeación y de revisión durante todo el desarrollo,
y como generadora de los artefactos mecánicos del proyecto.

Todo el método, planeación y decisiones de diseño son propias.
Traté de apegarme al ciclo de trabajo:

- Modelar el problema mediante tipos (_structs_, _enums_ y _traits_)
- Definir la estructura de métodos y funciones con sus firmas
- Especificar pruebas (en rojo, pero que compilen)
- Implementar hasta pasar las pruebas

Usé la herramienta para revisar el código escrito, y agregar algunas pruebas
para tener _suites_ más exhaustivas.

En algunas ocasiones donde había diferentes maneras de modelar el problema
pedí que me dijera pros y contras de cada opción, para decidir
de manera más informada sin tener que implementar por completo ninguna de las opciones
antes de decidir.

Esto fue particularmente útil para evitar la _abstracción y optimización prematura_.
En algunos casos escogí el camino más simple hasta tener un prototipo mínimo
funcional, y en refactorizaciones posteriores introduje abstracciones.

En algunos otros casos (particularmente con `JsonObject`) la herramienta
sugirió la introducción de abstracciones, bajo la petición de
buscar maneras de simplificar el código repetitivo.

Finalmente, usé la herramienta para generar scripts de Python como herramientas
auxiliares para generar escenas más complejas de lo que se podría hacer a mano
y para correr de forma ordenada y sistemática los _benchmarks_.

| Para qué la usé                                                   | En qué parte del entregable                                   |
| ----------------------------------------------------------------- | ------------------------------------------------------------- |
| Planeación de cada ciclo de trabajo, y para algunas pruebas rojas | `crates/tlauilmitl/src/*`, `decode/`, `surface/`, `renderer/` |
| Revisión y depuración del decodificador de JSON                   | `crates/tlauilmitl/src/decode/`, impls de `FromJson`          |
| Depuración del renderer de cola y del framebuffer                 | `renderer/queued.rs`, `renderer/seq.rs`                       |
| Generación mecánica de escenas y herramientas                     | `tools/gen_*.py`, `tools/bench.py`                            |
| Medición de rendimiento y gráficas                                | `bench/raw.tsv`, `bench/summary.tsv`, `bench/plot_*.png`      |

---

## 3. Prompts principales

```
analyze tlauilmitl that in turn consumes tlajtol-json.
I want you to focus on the parsing and decoding logic.
Is it good, bad, mid?
Also propose possible refactors ergonomics etc.
I think that parts seem verbose and overkill.
```

```
why are you proposing to have the main thread stitch together parts
of the framebuffer?
I think its better to have the threads each write directly to
a different part of the buffer. Maybe with chunks_mut we
can dispatch a part to each worker?
```

```
the render module seems to be getting big
what do you think about maybe splitting as
render/{mod.rs, tests.rs, seq.rs, chunked.rs, queued.rs} ???
```

```
i think i need to define some more types, and then have a very simple single
threaded raytracer before embarking on more things.
recall that the plan is to use type driven devel first, then TDD.
```

```
rust compiler is complaining about the closure in the queued renderer.
Also why having a receiver behind a mutex lock?
i think we should explore other alternatives
```

```
i am thinking of revisiting the render trait or something, so i can render with
the basic, basic parallel, and then one with a job dispatcher thread and several
worker threads
```

---

## 4. Cómo se incorporó o se descartó lo obtenido

| Qué produjo la herramienta                                                                                                                  | ¿Aceptado, modificado o descartado? | Por qué                                                                                                       | Dónde quedó                                          |
| ------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------- | ------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------- |
| Revisión del decodificador: propuso el helper `JsonObject` y la migración de todos los `FromJson`                                           | Aceptado                            | Eliminaba la duplicación y corregía rutas y tipos reportados en los errores                                   | `crates/tlauilmitl/src/decode/`, impls de `FromJson` |
| Detectó que la validación del rango de fov desapareció en una refactorización y **no había prueba que la cubriera**                         | Aceptado                            | Es una regresión real que se me pasó. Restauré el check y agregué pruebas rojas                               | `camera.rs`, `scene/tests.rs`                        |
| Detectó dos oráculos de prueba equivocados (normalización de `E2` y un píxel incorrecto en la simetría de cámara)                           | Aceptado                            | Las pruebas quedaban rojas aun con una implementación correcta                                                | pruebas de `camera.rs` y de `renderer/`              |
| Detectó el bug `Framebuffer::new(width, width)` analizando los píxeles del primer render                                                    | Aceptado                            | Las pruebas mínimas usaban imágenes cuadradas y no lo podían ver                                              | `renderer/seq.rs`                                    |
| Detectó que el renderer de cola inadvertidamente serializaba todo: el `while let` mantiene el `MutexGuard` vivo durante el cuerpo del ciclo | Aceptado                            | El raytracer no usaba más que un núcleo. Yo sospechaba del mutex. La herramienta encontró el mecanismo exacto | `renderer/queued.rs`                                 |
| Propuso una cola con `mpsc` y `Mutex<Receiver>` que **no compilaba**                                                                        | Modificado                          | Se rediseñó con un `VecDeque` protegido y el candado dura solo lo que dura un `pop`                           | `renderer/queued.rs`                                 |
| Escribió los generadores de escenas, el arnés de medición                                                                                   | Aceptado con modificaciones         | Corregí estilo, el eje de trabajadores (lineal), las escenas de esferas en las tablas                         | `tools/`, `bench/`                                   |

### 4.1 Si la usaron para el análisis: el contraste

|                                                                      |                                                                                                                                                                                           |
| -------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ¿Qué encontró la herramienta que ustedes **no** habían notado?       | La regresión silenciosa del rango de fov, los dos oráculos de prueba equivocados, el bug `new(width, width)` del framebuffer, el candado retenido durante todo el cuerpo del `while let`. |
| ¿Qué **no** encontró, que en este curso sí consideramos un problema? | Su diseño propuesto de concurrencia no compilaba.                                                                                                                                         |

### 4.2 ¿Cómo verificaron que lo que incorporaron era correcto?

- El método que seguí resultó muy eficaz para evitar o detectar bugs
  tempranamente, además de mantener una coherencia global, por lo que
  muchas veces el compilador de Rust y la suite de pruebas eran suficientes
  para detectar problemas potenciales.

- Ejecutando la suite completa después de cada cambio. El estado final es 102
  pruebas en verde (97 de la biblioteca y 5 del binario), y cada refactor se
  hizo con la misma suite pasando antes y después.

- Con pruebas que comparan los framebuffers de los tres renderers: cada
  estrategia (bloques y cola) produce exactamente el mismo buffer que la versión
  secuencial, en varios conteos de trabajadores y en más de una escena.

---

## 5. Reflexión

### 5.1 ¿Qué limitación concreta observaron **en esta actividad**?

La limitación más clara fue la concurrencia. La primera propuesta de la cola
de trabajo no compilaba: el préstamo del closure en `scope.spawn` y el buffer
"movido" mientras seguía prestado. El arreglo no salió de la herramienta. Salió
de preguntar por qué el receptor viajaba dentro de un candado, que era una
decisión suya sin justificación. La lección es que las garantías de Rust solo
sirven cuando hay criterio humano en el ciclo. La herramienta produce una
primera versión plausible, pero no entiende el préstamo que está creando.

También propuso dos veces oráculos de prueba con flotantes no exactos (`0.1 + 0.2 = 0.3`),
que hubieran producido pruebas que fallan de forma intermitente.

Esto lo evité después usando únicamente flotantes diádicos,
y posteriormente con un macro para verificaciones aproximadas (`assert_approx!`).

Por otro lado, la mayor fricción no vino de la herramienta, vino de una frontera que
impuse yo mismo: tratar `tlajtol-json` como una biblioteca inmutable.

Consumir mi propio lexer y parser como si fuera una dependencia de tercero me
pareció un buen ejercicio.
El costo fue que toda la ergonomía que le faltaba tuvo que reconstruirse del lado del consumidor.
El módulo `decode/` existe por eso: el helper `JsonObject`, las rutas de error y la validación de
tipos.

### 5.2 ¿Qué harían distinto la próxima vez?

El ciclo de trabajo lo volvería a usar casi igual. Modelar con tipos primero,
dejar que el compilador verifique y mantener a la IA como generadora de
borradores y revisora, con las pruebas rojas de árbitro.

En términos generales no hubo regresiones.
En algunos casos en que las refactorizaciones cambiaron la interfaz de las funciones
o de los métodos, bastó utilizar la información del compilador
para ajustar el código, y los tests garantizaron que la semántica se mantuviera.

La combinación entre el compilador de Rust (que es muy exigente)
junto con la suite de tests evitó caer en situaciones de regresiones inesperadas
o problemas difíciles de diagnosticar.

Lo que haría distinto es más bien sobre la biblioteca (tlajtol), no el flujo.
Eventualmente sería necesario mejorar la ergonomía de esta antes
de pretender compensar los defectos en las aplicaciones que la usan.

Pese al costo, la decisión de congelar para esta entrega la mantendría.
Me obligó a tratar mi propio código como una dependencia real,
y la capa de decodificación que surgió de esa restricción
me parece que es un ejercicio bastante realista de desarrollo de software.

---

## Firma

> Declaramos que entendemos y podemos explicar todo lo que entregamos,
> independientemente de las herramientas que hayamos utilizado.

| Nombre                         | Número de cuenta |
| ------------------------------ | ---------------- |
| Contreras Morales Román Ismael | 306049851        |
