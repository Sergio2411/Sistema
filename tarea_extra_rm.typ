#set page(
  paper: "a4",
  margin: (x: 1.0cm, top: 0.9cm, bottom: 0.9cm),
  footer: context text(7.5pt, fill: rgb("#718096"))[
    #grid(
      columns: (1fr, 1fr),
      align: (left, right),
      [Razonamiento Matemático • Ficha de Trabajo y Evaluación Extra],
      [Página #counter(page).display("1") de 2]
    )
  ]
)

#set text(font: "Liberation Sans", size: 8.5pt, lang: "es")
#set par(justify: true, leading: 0.42em)

// Componentes
#let header-card(title, subtitle) = block(
  width: 100%,
  stroke: 1.5pt + rgb("#2b6cb0"),
  radius: 5pt,
  fill: rgb("#ebf8ff"),
  inset: (x: 10pt, y: 6pt),
  below: 5pt,
  [
    #grid(
      columns: (1fr, auto),
      gutter: 12pt,
      align: (left + horizon, right + horizon),
      [
        #text(12pt, weight: "bold", fill: rgb("#2b6cb0"))[#title]\
        #text(8.5pt, weight: "bold", fill: rgb("#4a5568"))[#subtitle]
      ],
      [
        #set text(7.5pt)
        #table(
          columns: (auto, 115pt),
          stroke: none,
          inset: 1.5pt,
          [*Estudiante:*], [#line(length: 100%, stroke: 0.8pt + rgb("#718096"))],
          [*Grado y Secc:*], [#line(length: 100%, stroke: 0.8pt + rgb("#718096"))],
          [*Fecha:*], [#line(length: 100%, stroke: 0.8pt + rgb("#718096"))],
          [*Puntaje / Nota:*], [#line(length: 100%, stroke: 0.8pt + rgb("#718096"))],
        )
      ]
    )
  ]
)

#let topic-banner(title, badge-text, bg-color: rgb("#2b6cb0")) = block(
  width: 100%,
  fill: bg-color,
  radius: 4pt,
  inset: (x: 8pt, y: 4pt),
  below: 5pt,
  [
    #grid(
      columns: (1fr, auto),
      align: (left + horizon, right + horizon),
      text(9.5pt, weight: "bold", fill: white)[#title],
      box(fill: white.transparentize(80%), inset: (x: 6pt, y: 2pt), radius: 3pt)[
        #text(7.5pt, weight: "bold", fill: white)[#badge-text]
      ]
    )
  ]
)

#let test-card(num, title, body, opts, diagram: none) = block(
  width: 100%,
  stroke: 1pt + rgb("#cbd5e0"),
  radius: 4pt,
  fill: white,
  inset: 5.5pt,
  below: 4.5pt,
  [
    #grid(
      columns: (auto, 1fr),
      align: (left + horizon, right + horizon),
      text(8.5pt, weight: "bold", fill: rgb("#2b6cb0"))[Problema #num],
      text(7pt, weight: "bold", fill: rgb("#718096"))[#title]
    )
    #v(2pt)
    #text(8pt)[#body]
    #v(3pt)
    // Opciones con alternativas
    #block(
      width: 100%,
      fill: rgb("#f7fafc"),
      stroke: 0.5pt + rgb("#e2e8f0"),
      radius: 3pt,
      inset: (x: 5pt, y: 2.5pt),
      [
        #set text(7.5pt, weight: "bold")
        #grid(
          columns: (1fr, 1fr, 1fr, 1fr, 1fr),
          align: center,
          [a) #opts.at(0)],
          [b) #opts.at(1)],
          [c) #opts.at(2)],
          [d) #opts.at(3)],
          [e) #opts.at(4)]
        )
      ]
    )
    #v(2.5pt)
    // Cajón de resolución LIMPIO
    #rect(
      width: 100%,
      height: 48pt,
      stroke: (paint: rgb("#cbd5e0"), dash: "dashed"),
      radius: 3pt,
      fill: white,
      inset: 3.5pt
    )[
      #text(6.5pt, fill: rgb("#a0aec0"), style: "italic")[Resolución / Operaciones:]
      #if diagram != none [
        #v(2pt)
        #diagram
      ]
    ]
    #v(1.5pt)
    #grid(
      columns: (1fr, auto),
      align: (left + horizon, right + horizon),
      text(6.5pt, fill: rgb("#a0aec0"))[Marca con una X la alternativa correcta],
      [
        #text(7.5pt, weight: "bold", fill: rgb("#2d3748"))[Clave marcada: ]
        #box(width: 22pt, height: 13pt, stroke: 1.2pt + rgb("#2b6cb0"), radius: 2pt)[]
      ]
    )
  ]
)


// =========================================================================
// PÁGINA 1: TEMA 21 - CUATRO OPERACIONES (6 PROBLEMAS CON ALTERNATIVAS)
// =========================================================================

#header-card(
  "RAZONAMIENTO MATEMÁTICO • EVALUACIÓN Y TAREA EXTRA",
  "Ficha de Práctica con Alternativas Múltiples • Nivel Primaria"
)

#topic-banner(
  "📌 TEMA 21: CUATRO OPERACIONES • BANCO DE EJERCICIOS",
  "6 Problemas • Tipo Examen",
  bg-color: rgb("#2b6cb0")
)

#grid(
  columns: (1fr, 1fr),
  gutter: 7pt,
  test-card(
    "1", "Canje y equivalencia",
    [Un comerciante tiene *24 libretas* que cuestan *S/. 3* cada una. ¿Por cuántos plumones de *S/. 8* cada uno los puede canjear exactamente sin que sobre ni falte dinero?],
    ("6", "7", "8", "9", "12")
  ),
  test-card(
    "2", "Rendimiento y tiempo",
    [Para confeccionar *360 mochilas escolares*, un taller trabaja *9 horas diarias* y logra terminar una mochila cada *3 horas*. ¿Cuántos días necesitarán para fabricar las 360 mochilas?],
    ("90", "100", "120", "140", "180")
  ),
  test-card(
    "3", "Ganancia total y unidades",
    [Una librería compró un lote de cartucheras por un monto total de *S/. 340* y las vendió todas por *S/. 680*, ganando *S/. 5* por cada cartuchera. ¿Cuántas cartucheras compró en total?],
    ("62", "65", "68", "72", "75")
  ),
  test-card(
    "4", "Presupuesto y compra combinada",
    [Una mochila cuesta *S/. 120*, una casaca *S/. 90* y un buzo deportivo *S/. 80*. Si una madre de familia compra *2 mochilas, 3 casacas y 2 buzos*, ¿a cuánto ascenderá el gasto total?],
    ("S/. 620", "S/. 650", "S/. 670", "S/. 690", "S/. 710")
  ),
  test-card(
    "5", "Reparto proporcional (cuádruple)",
    [Se desea repartir una donación de *S/. 725* entre dos comedores populares, de modo que al primero le corresponda el *cuádruple* de lo que recibe el segundo. ¿Cuánto dinero recibe el segundo comedor?],
    ("S/. 125", "S/. 135", "S/. 145", "S/. 155", "S/. 165")
  ),
  test-card(
    "6", "Préstamo y cuotas mensuales",
    [Una familia canceló un préstamo bancario durante *2 años y 4 meses* pagando una cuota fija mensual. Si en total pagaron *S/. 10 360*, ¿cuál fue el valor de la cuota mensual? _(Dato: $2 " años y " 4 " meses" = 28 " meses"$)_],
    ("S/. 340", "S/. 360", "S/. 370", "S/. 380", "S/. 410")
  )
)

#pagebreak()


// =========================================================================
// PÁGINA 2: TEMA 22 - ORDENAMIENTO LINEAL (6 PROBLEMAS CON ALTERNATIVAS)
// =========================================================================

#header-card(
  "RAZONAMIENTO MATEMÁTICO • EVALUACIÓN Y TAREA EXTRA",
  "Ficha de Práctica con Alternativas Múltiples • Nivel Primaria"
)

#topic-banner(
  "📌 TEMA 22: ORDENAMIENTO LINEAL • BANCO DE EJERCICIOS",
  "6 Problemas • Tipo Examen",
  bg-color: rgb("#dd6b20")
)

// Diagramas limpios para soporte
#let empty-bench() = [
  #align(center)[
    #text(6pt, fill: rgb("#718096"))[Izq. #sym.arrow.r]
    #box(width: 20pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 20pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 20pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 20pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #box(width: 20pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[]
    #text(6pt, fill: rgb("#718096"))[#sym.arrow.l Der.]
  ]
]

#let empty-race() = [
  #align(center)[
    #text(6pt, fill: rgb("#718096"))[Meta #sym.arrow.l]
    #box(width: 17pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center+horizon)[#text(5.5pt)[1°]]]
    #box(width: 17pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center+horizon)[#text(5.5pt)[2°]]]
    #box(width: 17pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center+horizon)[#text(5.5pt)[3°]]]
    #box(width: 17pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center+horizon)[#text(5.5pt)[4°]]]
    #box(width: 17pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center+horizon)[#text(5.5pt)[5°]]]
    #box(width: 17pt, height: 14pt, stroke: 0.8pt + rgb("#718096"), radius: 2pt, fill: rgb("#edf2f7"))[#align(center+horizon)[#text(5.5pt)[6°]]]
  ]
]

#grid(
  columns: (1fr, 1fr),
  gutter: 7pt,
  test-card(
    "1", "Estaturas en centímetros",
    [Cinco primas comparan sus tallas: Andrea es *$2 upright(" cm")$ más alta* que Brenda; Brenda es *$3 upright(" cm")$ más alta* que Claudia; Diana es *$2 upright(" cm")$ más baja* que Brenda; y Andrea es *$1 upright(" cm")$ más baja* que Elena. *¿Quién es la más alta de todas?*],
    ("Andrea", "Brenda", "Claudia", "Diana", "Elena")
  ),
  test-card(
    "2", "Población de ciudades",
    [En un informe regional se observa que Cusco tiene más habitantes que Puno. Puno tiene menos habitantes que Chiclayo pero más que Tacna. Si Cusco tiene más habitantes que Chiclayo, *¿cuál ciudad tiene la mayor cantidad de habitantes?*],
    ("Puno", "Chiclayo", "Tacna", "Cusco", "No se sabe")
  ),
  test-card(
    "3", "Fila con extremos y centro",
    [Cinco amigos (Franco, Gonzalo, Hugo, Iván y Javier) se sientan en una fila de cinco butacas. Franco se sienta en el extremo izquierdo y Javier en el extremo derecho. Gonzalo se sienta junto a Franco, e Iván junto a Javier. *¿Quién está sentado al medio?*],
    ("Gonzalo", "Hugo", "Iván", "Franco", "Javier"),
    diagram: empty-bench()
  ),
  test-card(
    "4", "Carrera y orden de llegada",
    [En una carrera escolar: Matías llegó antes que Nicolás y después que Osvaldo. Osvaldo llegó después que Patricio, y Patricio llegó después que Rodrigo. Sergio llegó después que Nicolás. *¿Quién cruzó la meta en primer lugar?*],
    ("Patricio", "Osvaldo", "Matías", "Rodrigo", "Sergio"),
    diagram: empty-race()
  ),
  test-card(
    "5", "Edades encadenadas (el menor)",
    [Tomás es mayor que Víctor. Manuel es menor que Gabriel. Joaquín es menor que Manuel. Víctor es mayor que Gabriel. *¿Quién es el menor de los cinco amigos?*],
    ("Gabriel", "Manuel", "Víctor", "Tomás", "Joaquín")
  ),
  test-card(
    "6", "Posición relativa desde un extremo",
    [Cinco personas se sientan en una fila de 5 sillas: Camila está en el extremo izquierdo. Daniel se sienta entre Brenda y Eduardo. Brenda está junto a Camila. Eduardo está a la izquierda de Fernando. *¿Quién ocupa la 4ta posición desde la derecha?*],
    ("Camila", "Brenda", "Daniel", "Eduardo", "Fernando"),
    diagram: empty-bench()
  )
)
