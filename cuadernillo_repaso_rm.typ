#set page(
  paper: "a4",
  margin: (x: 1.1cm, top: 1.0cm, bottom: 1.0cm),
  footer: context text(7.5pt, fill: rgb("#718096"))[
    #grid(
      columns: (1fr, 1fr),
      align: (left, right),
      [Razonamiento Matemático • Nivel Primaria],
      [Página #counter(page).display("1")]
    )
  ]
)

#set text(font: "Liberation Sans", size: 8.5pt, lang: "es")
#set par(justify: true, leading: 0.45em)

// --- COMPONENTES REUTILIZABLES ---

#let header-card(title, subtitle, info-right: none) = block(
  width: 100%,
  stroke: 1.5pt + rgb("#2b6cb0"),
  radius: 5pt,
  fill: rgb("#ebf8ff"),
  inset: (x: 10pt, y: 7pt),
  below: 6pt,
  [
    #grid(
      columns: (1fr, auto),
      gutter: 12pt,
      align: (left + horizon, right + horizon),
      [
        #text(12.5pt, weight: "bold", fill: rgb("#2b6cb0"))[#title]\
        #text(8.5pt, weight: "bold", fill: rgb("#4a5568"))[#subtitle]
      ],
      [
        #if info-right != none {
          info-right
        } else [
          #set text(7.5pt)
          #table(
            columns: (auto, 110pt),
            stroke: none,
            inset: 1.5pt,
            [*Estudiante:*], [#line(length: 100%, stroke: 0.8pt + rgb("#718096"))],
            [*Grado y Secc:*], [#line(length: 100%, stroke: 0.8pt + rgb("#718096"))],
            [*Fecha:*], [#line(length: 100%, stroke: 0.8pt + rgb("#718096"))],
            [*Docente / Papito:*], [#line(length: 100%, stroke: 0.8pt + rgb("#718096"))],
          )
        ]
      ]
    )
  ]
)

#let topic-banner(title, time-badge, bg-color: rgb("#2b6cb0")) = block(
  width: 100%,
  fill: bg-color,
  radius: 4pt,
  inset: (x: 8pt, y: 4.5pt),
  below: 6pt,
  [
    #grid(
      columns: (1fr, auto),
      align: (left + horizon, right + horizon),
      text(10pt, weight: "bold", fill: white)[#title],
      box(fill: white.transparentize(80%), inset: (x: 6pt, y: 2pt), radius: 3pt)[
        #text(7.5pt, weight: "bold", fill: white)[#time-badge]
      ]
    )
  ]
)

#let fill-box(w: 60pt) = box(width: w, stroke: (bottom: 1pt + rgb("#2b6cb0")), baseline: 2pt)[]

// Tarjeta de ejercicio con cajón LIMPIO para el estudiante
#let exercise-card(num, is-model, body, prompt-res: none, rpta-width: 60pt) = block(
  width: 100%,
  stroke: 1pt + (if is-model { rgb("#3182ce") } else { rgb("#dd6b20") }),
  radius: 4pt,
  fill: (if is-model { rgb("#fcfdff") } else { rgb("#fffaf0") }),
  inset: 6pt,
  below: 5pt,
  [
    #grid(
      columns: (auto, 1fr),
      align: (left + horizon, right + horizon),
      text(8.5pt, weight: "bold", fill: rgb("#1a202c"))[Ejercicio #num],
      box(
        fill: (if is-model { rgb("#3182ce") } else { rgb("#dd6b20") }),
        inset: (x: 4pt, y: 1.5pt),
        radius: 2pt
      )[
        #text(6.5pt, weight: "bold", fill: white)[
          #(if is-model { "MODELO GUIADO (CLASE)" } else { "MELLIZO / ESPEJO (PRACTICA)" })
        ]
      ]
    )
    #v(2.5pt)
    #text(8pt)[#body]
    #v(3pt)
    #rect(
      width: 100%,
      height: 48pt,
      stroke: (paint: rgb("#cbd5e0"), dash: "dashed"),
      radius: 3pt,
      fill: white,
      inset: 4pt
    )[
      #text(6.5pt, fill: rgb("#a0aec0"), style: "italic")[Resolución / Operaciones:]
      #if prompt-res != none [
        #v(3pt)
        #prompt-res
      ]
    ]
    #v(2pt)
    #align(right)[
      #text(7.5pt, weight: "bold", fill: rgb("#2d3748"))[Rpta: ]
      #box(width: rpta-width, stroke: (bottom: 1.2pt + rgb("#2d3748")), baseline: 2pt)[]
    ]
  ]
)

// Ítem de tarea con cajón LIMPIO para el estudiante
#let homework-item(num, title, body, rpta-width: 50pt) = block(
  width: 100%,
  stroke: 0.8pt + rgb("#d6bcfa"),
  radius: 4pt,
  fill: white,
  inset: 5pt,
  [
    #text(7.5pt, weight: "bold", fill: rgb("#6b46c1"))[#num. #title]\
    #v(1pt)
    #text(7.5pt)[#body]\
    #v(2pt)
    #rect(
      width: 100%,
      height: 32pt,
      stroke: (paint: rgb("#cbd5e0"), dash: "dashed"),
      radius: 2pt,
      fill: white,
      inset: 3pt
    )[
      #text(6.5pt, fill: rgb("#a0aec0"), style: "italic")[Resolución:]
    ]
    #v(1.5pt)
    #align(right)[
      #text(7pt, weight: "bold", fill: rgb("#2d3748"))[Rpta: ]
      #box(width: rpta-width, stroke: (bottom: 1pt + rgb("#2d3748")), baseline: 2pt)[]
    ]
  ]
)


// =========================================================================
// PÁGINA 1: TEMA 21 - CUATRO OPERACIONES (PARTE 1: TEORÍA + PAREJAS 1, 2, 3)
// =========================================================================

#header-card(
  "RAZONAMIENTO MATEMÁTICO",
  "Balotario Oficial de Repaso Bimestral • Primaria"
)

#topic-banner(
  "TEMA 21: CUATRO OPERACIONES",
  "⏱️ Bloque 1 (60 min)",
  bg-color: rgb("#2b6cb0")
)

// Marco Teórico Rellenable
#block(
  width: 100%,
  stroke: 1.2pt + rgb("#bee3f8"),
  radius: 4pt,
  fill: rgb("#f7fafc"),
  inset: 6pt,
  below: 6pt,
  [
    #text(8pt, weight: "bold", fill: rgb("#2b6cb0"))[🧠 I. MARCO TEÓRICO: COMPLETA LOS TÉRMINOS Y PROPIEDADES]
    #v(2pt)
    #grid(
      columns: (1fr, 1fr),
      gutter: 6pt,
      [
        #set text(7.5pt)
        *1. Adición:* En $a + b = c$, $a$ y $b$ son los #fill-box(w: 60pt) y $c$ es la #fill-box(w: 50pt).\
        • _Conmutativa:_ $4 + 7 = 7 + $ #fill-box(w: 22pt) $= 11$.\
        • _Neutro aditivo:_ $m + 0 = $ #fill-box(w: 22pt).
      ],
      [
        #set text(7.5pt)
        *2. Sustracción:* En $a - b = c$, donde:\
        $a$: #fill-box(w: 48pt), $b$: #fill-box(w: 48pt), $c$: #fill-box(w: 48pt).\
        • Condición en $NN$: $a >= b$. Comprobación: $a = b + $ #fill-box(w: 30pt).
      ],
      [
        #set text(7.5pt)
        *3. Multiplicación:* En $a times b = P$:\
        $a$ y $b$ se llaman #fill-box(w: 55pt) y $P$ es el #fill-box(w: 55pt).
      ],
      [
        #set text(7.5pt)
        *4. División:* En $D | d$ con cociente $c$ y residuo $r$:\
        • Algoritmo fundamental: $D = (d times c) + $ #fill-box(w: 30pt).
      ]
    )
  ]
)

// Pareja 1: Distancias
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "1", true,
    [La cima de una montaña se encuentra a *$3600 upright(" m")$* sobre el nivel del mar. Si un alpinista se encuentra a *$1750 upright(" m")$*, ¿qué distancia le falta para llegar a la cima?],
    rpta-width: 65pt
  ),
  exercise-card(
    "1-M", false,
    [Un dron de exploración debe elevarse hasta *$4800 upright(" m")$*. Si actualmente se encuentra a *$2920 upright(" m")$*, ¿cuántos metros le faltan ascender para llegar a la meta?],
    rpta-width: 65pt
  )
)

// Pareja 2: Pesos directos
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "2", true,
    [Martín pesa *$27 upright(" kg")$ más* que Sandro. Si Sandro pesa *$47 upright(" kg")$*, ¿cuánto pesa Martín?],
    rpta-width: 65pt
  ),
  exercise-card(
    "2-M", false,
    [Rodrigo pesa *$19 upright(" kg")$ más* que Renato. Si Renato pesa *$54 upright(" kg")$*, ¿cuánto pesa Rodrigo?],
    rpta-width: 65pt
  )
)

// Pareja 3: Relaciones encadenadas
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "3", true,
    [Palmira pesa *$13 upright(" kg")$ más* que Sofía, y Sofía pesa *$7 upright(" kg")$ menos* que Matilde. Si Matilde pesa *$63 upright(" kg")$*, ¿cuánto pesa Palmira?],
    rpta-width: 65pt
  ),
  exercise-card(
    "3-M", false,
    [Daniela tiene *S/. 15 más* que Lucía, y Lucía tiene *S/. 8 menos* que Matías. Si Matías tiene *S/. 42*, ¿cuánto dinero tiene Daniela?],
    rpta-width: 65pt
  )
)

#pagebreak()


// =========================================================================
// PÁGINA 2: TEMA 21 - CUATRO OPERACIONES (PARTE 2 + TAREA)
// =========================================================================

#topic-banner(
  "TEMA 21: CUATRO OPERACIONES (Continuación de Clase)",
  "Práctica y Tarea",
  bg-color: rgb("#2b6cb0")
)

// Pareja 4: Edades futuras
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "4", true,
    [Marco tiene *$7$ años más* que Miluska. Si dentro de *$9$ años* Miluska tendrá *$42$ años*, ¿cuál es la edad actual de Marco?],
    rpta-width: 65pt
  ),
  exercise-card(
    "4-M", false,
    [Fabián tiene *$6$ años más* que Valeria. Si dentro de *$8$ años* Valeria tendrá *$26$ años*, ¿cuál es la edad actual de Fabián?],
    rpta-width: 65pt
  )
)

// Pareja 5: Tasas y tiempo
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "5", true,
    [El corazón de una persona late en promedio *$70$ veces por minuto*. ¿Cuántas veces latirá en un día completo? _(Dato: $1 " día" = 24 times 60 = 1440 " min"$)_],
    rpta-width: 65pt
  ),
  exercise-card(
    "5-M", false,
    [Una máquina envasadora sella *$45$ bolsas por minuto*. ¿Cuántas bolsas sellará en total si trabaja sin parar durante un día completo ($24$ horas)?],
    rpta-width: 65pt
  )
)

// Pareja 6: División y costo
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "6", true,
    [Si Martín compró *$19$ equipos de música* iguales a *S/. 6479* en total, ¿cuánto costó cada equipo?],
    rpta-width: 65pt
  ),
  exercise-card(
    "6-M", false,
    [Un colegio compró *$17$ computadoras portátiles* idénticas por un monto total de *S/. 5865*. ¿Cuánto costó cada computadora?],
    rpta-width: 65pt
  )
)

#v(2pt)

// Tarea Tema 21 - Cajas Limpias
#block(
  width: 100%,
  stroke: 1.5pt + rgb("#805ad5"),
  radius: 5pt,
  fill: rgb("#faf5ff"),
  inset: 6pt,
  [
    #grid(
      columns: (1fr, auto),
      align: (left + horizon, right + horizon),
      text(8.5pt, weight: "bold", fill: rgb("#6b46c1"))[🏠 TAREA DOMICILIARIA - TEMA 21],
      box(fill: rgb("#805ad5"), inset: (x: 5pt, y: 1.5pt), radius: 2pt)[
        #text(6.5pt, weight: "bold", fill: white)[CONSOLIDACIÓN INDIVIDUAL]
      ]
    )
    #v(3pt)
    #grid(
      columns: (1fr, 1fr),
      gutter: 6pt,
      homework-item(
        "1", "Reparto con el triple (Estilo pág. 89)",
        [Se desea repartir *S/. 824* entre dos personas, de modo que a la primera le corresponda el *triple* de la segunda. ¿Cuánto recibe la segunda persona?],
        rpta-width: 50pt
      ),
      homework-item(
        "2", "Ahorro fijo mensual (Estilo pág. 89)",
        [El papá de Julito depositó durante *$3$ años y medio* la suma de *S/. 14 490* a cuota fija mensual. ¿Cuál es esa cuota? _($3.5 " años" = 42 " meses"$)_],
        rpta-width: 50pt
      ),
      homework-item(
        "3", "Edificio y oficinas (Estilo pág. 89)",
        [Un edificio cuenta con *$135$ oficinas*. Si en cada piso hay exactamente *$9$ oficinas*, ¿con cuántos pisos cuenta el edificio?],
        rpta-width: 50pt
      ),
      homework-item(
        "4", "Presupuesto combinado (Estilo pág. 88)",
        [Un escritorio vale *S/. 650*, una silla *S/. 150* y una lámpara *S/. 60*. ¿Cuánto se gasta al comprar *2 escritorios, 3 sillas y 5 lámparas*?],
        rpta-width: 50pt
      )
    )
  ]
)

#pagebreak()


// =========================================================================
// PÁGINA 3: TEMA 22 - ORDENAMIENTO LINEAL (PARTE 1: TEORÍA + PAREJAS 1, 2, 3)
// =========================================================================

#header-card(
  "RAZONAMIENTO MATEMÁTICO",
  "Balotario Oficial de Repaso Bimestral • Primaria"
)

#topic-banner(
  "TEMA 22: ORDENAMIENTO LINEAL (HORIZONTAL Y VERTICAL)",
  "⏱️ Bloque 2 (60 min)",
  bg-color: rgb("#dd6b20")
)

// Marco Teórico Rellenable
#block(
  width: 100%,
  stroke: 1.2pt + rgb("#fbd38d"),
  radius: 4pt,
  fill: rgb("#fffaf0"),
  inset: 6pt,
  below: 6pt,
  [
    #text(8pt, weight: "bold", fill: rgb("#c05621"))[🧠 I. MARCO TEÓRICO: COMPLETA LOS CONCEPTOS Y PALABRAS CLAVE]
    #v(2pt)
    #grid(
      columns: (1fr, 1fr),
      gutter: 6pt,
      [
        #set text(7.5pt)
        *1. Ordenamiento Horizontal:*\
        • Extremo Izquierdo = Punto Cardinal: #fill-box(w: 65pt) (Oeste).\
        • Extremo Derecho = Punto Cardinal: #fill-box(w: 65pt) (Este).\
        • Ejemplos: Carreras de autos, bancas, personas en fila.
      ],
      [
        #set text(7.5pt)
        *2. Ordenamiento Vertical:*\
        • Hacia Arriba = #fill-box(w: 55pt) / Más alto / Mayor nota.\
        • Hacia Abajo = #fill-box(w: 55pt) / Más bajo / Menor nota.\
        • Ejemplos: Pisos de un edificio, tallas, edades.
      ],
      grid.cell(colspan: 2)[
        #set text(7.5pt)
        *3. Términos Indispensables:* «*Adyacente*» significa: #fill-box(w: 120pt) (pegado, sin nadie en medio).\
        «*Entre*» significa estar ubicado en medio de dos elementos indicados.
      ]
    )
  ]
)

// Pareja 1: Estaturas Vertical
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "1", true,
    [Juana es más alta que Raúl y Pedro es más alto que Juana.\
    *¿Cuál es el orden de MAYOR a MENOR según la estatura?*],
    rpta-width: 90pt
  ),
  exercise-card(
    "1-M", false,
    [Rosario es más alta que Lucero y Milagros es más alta que Rosario.\
    *¿Cuál es el orden de MENOR a MAYOR según la estatura?*],
    rpta-width: 90pt
  )
)

// Pareja 2: Edades Encadenadas
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "2", true,
    [Pedro es mayor que Luis. Anselmo es menor que Antonio. Zamir es menor que Anselmo. Luis es mayor que Antonio. *¿Quién es el menor de todos?*],
    rpta-width: 65pt
  ),
  exercise-card(
    "2-M", false,
    [Mateo es mayor que Nicolás. Daniel es menor que Carlos. Kevin es menor que Daniel. Nicolás es mayor que Carlos. *¿Quién es el menor de todos?*],
    rpta-width: 65pt
  )
)

// Casilleros LIMPIOS para la banca (para que el alumno escriba los nombres)
#let empty-bench-diagram() = [
  #align(center)[
    #text(6.5pt, fill: rgb("#718096"))[Izq. (Oeste) #sym.arrow.r]
    #h(3pt)
    #box(width: 28pt, height: 20pt, stroke: 1pt + rgb("#4a5568"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(2pt)
    #box(width: 28pt, height: 20pt, stroke: 1pt + rgb("#4a5568"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(2pt)
    #box(width: 28pt, height: 20pt, stroke: 1pt + rgb("#4a5568"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(2pt)
    #box(width: 28pt, height: 20pt, stroke: 1pt + rgb("#4a5568"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(2pt)
    #box(width: 28pt, height: 20pt, stroke: 1pt + rgb("#4a5568"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(3pt)
    #text(6.5pt, fill: rgb("#718096"))[#sym.arrow.l Der. (Este)]
  ]
]

// Pareja 3: Bancas con cajones limpios
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "3", true,
    [En una banca se sientan 5 personas: Raúl, Víctor, Ramiro, Daniel y José. Raúl y Daniel están a los extremos. Ramiro entre Víctor y José. Víctor junto y a la izquierda de Daniel. *¿Quién está junto y a la derecha de Raúl?*],
    prompt-res: empty-bench-diagram(),
    rpta-width: 65pt
  ),
  exercise-card(
    "3-M", false,
    [En una banca se sientan 5 amigos: Andrés, Carlos, Boris, David y Esteban. Andrés y Esteban están a los extremos. Boris entre Carlos y David. Carlos junto y a la izquierda de Esteban. *¿Quién está junto y a la derecha de Andrés?*],
    prompt-res: empty-bench-diagram(),
    rpta-width: 65pt
  )
)

#pagebreak()


// =========================================================================
// PÁGINA 4: TEMA 22 - ORDENAMIENTO LINEAL (PARTE 2 + TAREA)
// =========================================================================

#topic-banner(
  "TEMA 22: ORDENAMIENTO LINEAL (Continuación de Clase)",
  "Práctica y Tarea",
  bg-color: rgb("#dd6b20")
)

// Casilleros LIMPIOS para carreras
#let race-diagram() = [
  #align(center)[
    #text(6.5pt, fill: rgb("#718096"))[Meta #sym.arrow.l]
    #h(2pt)
    #box(width: 20pt, height: 16pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center + horizon)[#text(6pt, fill: rgb("#718096"))[1°]]]
    #h(1.5pt)
    #box(width: 20pt, height: 16pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center + horizon)[#text(6pt, fill: rgb("#718096"))[2°]]]
    #h(1.5pt)
    #box(width: 20pt, height: 16pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center + horizon)[#text(6pt, fill: rgb("#718096"))[3°]]]
    #h(1.5pt)
    #box(width: 20pt, height: 16pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center + horizon)[#text(6pt, fill: rgb("#718096"))[4°]]]
    #h(1.5pt)
    #box(width: 20pt, height: 16pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center + horizon)[#text(6pt, fill: rgb("#718096"))[5°]]]
    #h(1.5pt)
    #box(width: 20pt, height: 16pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center + horizon)[#text(6pt, fill: rgb("#718096"))[6°]]]
  ]
]

// Pareja 4: Carrera de autos (cajones limpios)
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "4", true,
    [Al finalizar una carrera: Auto A llegó antes que B y después que C. C llegó después que D y ésta después que E. F llegó después de B.\
    *¿Quién llegó primero y quién en último lugar?*],
    prompt-res: race-diagram(),
    rpta-width: 80pt
  ),
  exercise-card(
    "4-M", false,
    [En una carrera de ciclismo: Mauro llegó antes que Nico y después que Omar. Omar llegó después que Pepe y éste después que Quique. Rodrigo llegó después de Nico. *¿Quién ganó la competencia (1° puesto)?*],
    prompt-res: race-diagram(),
    rpta-width: 65pt
  )
)

// Casilleros LIMPIOS para casos de cine
#let cases-diagram() = [
  #align(center)[
    #text(6.5pt)[Caso 1: ]
    #box(width: 22pt, height: 15pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 22pt, height: 15pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 22pt, height: 15pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 22pt, height: 15pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(6pt)
    #text(6.5pt)[Caso 2: ]
    #box(width: 22pt, height: 15pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 22pt, height: 15pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 22pt, height: 15pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 22pt, height: 15pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
  ]
]

// Pareja 5: Cantidad de ordenamientos posibles (cajones limpios)
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "5", true,
    [Cuatro amigos van al cine y se sientan en una fila: Carmen y Gabriela *no* se sientan al lado de Juana. Carmen se sienta *adyacente* a Adela y Gabriela. *¿Cuántos ordenamientos son posibles?*],
    prompt-res: cases-diagram(),
    rpta-width: 75pt
  ),
  exercise-card(
    "5-M", false,
    [Cuatro hermanos se sientan en 4 butacas de teatro: Beto y Diego *no* se sientan al lado de Alberto. Beto se sienta *adyacente* a Carlos y Diego. *¿Cuántos ordenamientos son posibles?*],
    prompt-res: cases-diagram(),
    rpta-width: 75pt
  )
)

// Casilleros LIMPIOS para fila de cine
#let seats-diagram() = [
  #align(center)[
    #text(6.5pt, fill: rgb("#718096"))[Izq. #sym.arrow.r]
    #h(2pt)
    #box(width: 24pt, height: 17pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(1.5pt)
    #box(width: 24pt, height: 17pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(1.5pt)
    #box(width: 24pt, height: 17pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(1.5pt)
    #box(width: 24pt, height: 17pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(1.5pt)
    #box(width: 24pt, height: 17pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #h(2pt)
    #text(6.5pt, fill: rgb("#718096"))[#sym.arrow.l Der.]
  ]
]

// Pareja 6: Fila con 5 asientos (cajones limpios)
#grid(
  columns: (1fr, 1fr),
  gutter: 8pt,
  exercise-card(
    "6", true,
    [Cinco amigos ocupan una fila de 5 asientos: Alondra está al extremo izquierdo. Paolo al lado de Andrea y Sebastián. Matías a la derecha de Sebastián (junto a Alondra). *¿Quién ocupa la 4ta posición desde la derecha?*],
    prompt-res: seats-diagram(),
    rpta-width: 65pt
  ),
  exercise-card(
    "6-M", false,
    [Cinco amigas ocupan 5 asientos: Brenda está al extremo izquierdo. Fiorella está al lado de Claudia y Gina. Jimena a la derecha de Gina (junto a Brenda). *¿Quién está sentada exactamente en el centro?*],
    prompt-res: seats-diagram(),
    rpta-width: 65pt
  )
)

#v(2pt)

// Tarea Tema 22 - Cajas Limpias
#block(
  width: 100%,
  stroke: 1.5pt + rgb("#dd6b20"),
  radius: 5pt,
  fill: rgb("#fffaf0"),
  inset: 6pt,
  [
    #grid(
      columns: (1fr, auto),
      align: (left + horizon, right + horizon),
      text(8.5pt, weight: "bold", fill: rgb("#c05621"))[🏠 TAREA DOMICILIARIA - TEMA 22],
      box(fill: rgb("#dd6b20"), inset: (x: 5pt, y: 1.5pt), radius: 2pt)[
        #text(6.5pt, weight: "bold", fill: white)[CONSOLIDACIÓN INDIVIDUAL]
      ]
    )
    #v(3pt)
    #grid(
      columns: (1fr, 1fr),
      gutter: 6pt,
      homework-item(
        "1", "Estatura en centímetros (Estilo pág. 94)",
        [Pablo es *$1 upright(" cm")$ más alto* que Mario; Mario es *$2 upright(" cm")$ más alto* que Aldo; Bruno es *$1 upright(" cm")$ menor* que Mario y Pablo es *$2 upright(" cm")$ menor* que Jorge. *¿Quién es el más alto de todos?*],
        rpta-width: 50pt
      ),
      homework-item(
        "2", "Habitantes de ciudades (Estilo pág. 94)",
        [Ica tiene más habitantes que Chincha. Chincha tiene menos habitantes que Huancayo pero más que Tumbes. Si Ica tiene más habitantes que Huancayo, *¿cuál ciudad tiene más habitantes?*],
        rpta-width: 50pt
      ),
      homework-item(
        "3", "Edificio de 4 pisos (Estilo pág. 94)",
        [En un edificio de 4 pisos viven las familias: López, Gómez, Silva y Castro (una por piso). Los López viven arriba de los Silva. Los Gómez en el piso 4. Los Castro abajo de los Silva. *¿Quién vive en el 2° piso?*],
        rpta-width: 50pt
      ),
      homework-item(
        "4", "Fila con extremos y centro (Estilo pág. 94)",
        [Bruno, Saúl, Nino, Sandro y Mario están sentados en fila. Saúl está en un extremo y Nino en el otro. Sandro al lado de Saúl y Bruno al lado de Nino. *¿Quién está sentado al centro exacto?*],
        rpta-width: 50pt
      )
    )
  ]
)

#pagebreak()


// =========================================================================
// PÁGINA 5: SOLUCIONARIO COMPLETO Y GUÍA DEL DOCENTE / PAPITO
// =========================================================================

#header-card(
  "GUÍA DEL DOCENTE Y PAPITO",
  "Solucionario Paso a Paso con Ecuaciones y Procedimientos",
  info-right: [
    #box(fill: rgb("#276749"), inset: (x: 8pt, y: 4pt), radius: 3pt)[
      #text(7.5pt, weight: "bold", fill: white)[USO EXCLUSIVO TUTOR / DOCENTE]
    ]\
    #v(2pt)
    #text(7pt, fill: rgb("#4a5568"))[Respuestas y Planteos de Verificación]
  ]
)

#grid(
  columns: (1fr, 1fr),
  gutter: 10pt,
  [
    #block(
      width: 100%,
      stroke: 1.2pt + rgb("#3182ce"),
      radius: 4pt,
      fill: rgb("#ebf8ff"),
      inset: 7pt,
      [
        #text(8.5pt, weight: "bold", fill: rgb("#2b6cb0"))[📌 SOLUCIONARIO: TEMA 21 (CUATRO OPERACIONES)]
        #v(3pt)
        #set text(7.5pt)
        *Marco Teórico:*
        1. sumandos / suma | 4 | $m$ \
        2. minuendo / sustraendo / diferencia | $c$ (Diferencia) \
        3. factores / producto \
        4. Dividendo / cociente / residuo ($r$)
        
        #v(3pt)
        *Ejercicios de Clase (Modelo y Espejo):*
        - *Ej 1:* $3600 - 1750 = bold(1850 upright(" m"))$
        - *Ej 1-M:* $4800 - 2920 = bold(1880 upright(" m"))$
        - *Ej 2:* $47 + 27 = bold(74 upright(" kg"))$
        - *Ej 2-M:* $54 + 19 = bold(73 upright(" kg"))$
        - *Ej 3:* Sofía $= 63 - 7 = 56 upright(" kg")$; Palmira $= 56 + 13 = bold(69 upright(" kg"))$
        - *Ej 3-M:* Lucía $= 42 - 8 = 34$; Daniela $= 34 + 15 = bold("S/. 49")$
        - *Ej 4:* Miluska hoy $= 42 - 9 = 33$; Marco hoy $= 33 + 7 = bold(40 " años")$
        - *Ej 4-M:* Valeria hoy $= 26 - 8 = 18$; Fabián hoy $= 18 + 6 = bold(24 " años")$
        - *Ej 5:* $1 " día" = 1440 " min" ==> 70 times 1440 = bold(100 800 " latidos")$
        - *Ej 5-M:* $45 times 1440 = bold(64 800 " bolsas")$
        - *Ej 6:* $6479 div 19 = bold("S/. 341")$
        - *Ej 6-M:* $5865 div 17 = bold("S/. 345")$

        #v(3pt)
        *Tarea Domiciliaria Tema 21:*
        - *1:* $x + 3 x = 824 ==> 4 x = 824 ==> x = bold("S/. 206")$
        - *2:* $3.5 " años" = 42 " meses" ==> 14 490 div 42 = bold("S/. 345 al mes")$
        - *3:* $135 div 9 = bold(15 " pisos")$
        - *4:* $(2 times 650) + (3 times 150) + (5 times 60) = 1300 + 450 + 300 = bold("S/. 2050")$
      ]
    )
  ],
  [
    #block(
      width: 100%,
      stroke: 1.2pt + rgb("#dd6b20"),
      radius: 4pt,
      fill: rgb("#fffaf0"),
      inset: 7pt,
      [
        #text(8.5pt, weight: "bold", fill: rgb("#c05621"))[📌 SOLUCIONARIO: TEMA 22 (ORDENAMIENTO LINEAL)]
        #v(3pt)
        #set text(7.5pt)
        *Marco Teórico:*
        1. Horizontal: Oeste / Este
        2. Vertical: Arriba (Mayor) / Abajo (Menor)
        3. Adyacente: «junto a... / pegado / sin intermediarios»

        #v(3pt)
        *Ejercicios de Clase (Modelo y Espejo):*
        - *Ej 1:* Mayor a menor: $bold("Pedro" > "Juana" > "Raúl")$
        - *Ej 1-M:* Menor a mayor: $bold("Lucero" < "Rosario" < "Milagros")$
        - *Ej 2:* Pedro > Luis > Antonio > Anselmo > Zamir $==>$ Menor: $bold("Zamir")$
        - *Ej 2-M:* Mateo > Nicolás > Carlos > Daniel > Kevin $==>$ Menor: $bold("Kevin")$
        - *Ej 3:* Fila: [Raúl] [José] [Ramiro] [Víctor] [Daniel] $==>$ Junto a der. de Raúl: $bold("José")$
        - *Ej 3-M:* Fila: [Andrés] [David] [Boris] [Carlos] [Esteban] $==>$ Junto a der. de Andrés: $bold("David")$
        - *Ej 4:* Orden: $E > D > C > A > B > F ==> bold("1°: E, Último: F")$
        - *Ej 4-M:* Orden: Quique > Pepe > Omar > Mauro > Nico > Rodrigo $==>$ Ganó: $bold("Quique")$
        - *Ej 5:* Existen $bold(2 " ordenamientos")$ (Juana-Adela-Carmen-Gabriela ó Gabriela-Carmen-Adela-Juana)
        - *Ej 5-M:* Existen $bold(2 " ordenamientos")$ (Alberto-Carlos-Beto-Diego ó Diego-Beto-Carlos-Alberto)
        - *Ej 6:* [Alondra] [Sebastián] [Paolo] [Andrea] [Matías] $==>$ 4° desde der: $bold("Sebastián")$
        - *Ej 6-M:* [Brenda] [Gina] [Fiorella] [Claudia] [Jimena] $==>$ Centro: $bold("Fiorella")$

        #v(3pt)
        *Tarea Domiciliaria Tema 22:*
        - *1:* Jorge ($h+5$) > Pablo ($h+3$) > Mario ($h+2$) > Aldo ($h$) $==>$ Más alto: $bold("Jorge")$
        - *2:* Ica > Huancayo > Chincha > Tumbes $==>$ Más habitantes: $bold("Ica")$
        - *3:* 4°: Gómez, 3°: López, 2°: Silva, 1°: Castro $==>$ 2° piso: $bold("Familia Silva")$
        - *4:* [Saúl] [Sandro] [*Mario*] [Bruno] [Nino] $==>$ Al centro: $bold("Mario")$
      ]
    )
  ]
)

#v(8pt)

#block(
  width: 100%,
  stroke: 1pt + rgb("#38a169"),
  radius: 4pt,
  fill: rgb("#f0fff4"),
  inset: 6pt,
  [
    #text(8pt, weight: "bold", fill: rgb("#276749"))[💡 RECOMENDACIONES DE CONDUCCIÓN PEDAGÓGICA (SESIÓN DE 2 HORAS)]\
    #set text(7.5pt)
    1. *Método Yo hago, Hacemos, Tú haces:* El docente/papito modela el _Ejercicio Modelo_, el estudiante completa los pasos y pasa inmediatamente a resolver de manera autónoma el _Ejercicio Espejo_.
    2. *Gráficos Obligatorios en Ordenamiento Lineal:* Insistir en que el niño dibuje siempre su recta (horizontal con flechas Este/Oeste o vertical con $+ / -$). No permitir resolver mentalmente sin plasmar el esquema.
    3. *Manejo del tiempo:* 55 min para Tema 21, pausa activa de 10 min, 55 min para Tema 22.
  ]
)
