# Sonido de la banda · Pulso 4.4.0

Las versiones de Windows y Pulso.html incluyen el mismo banco de 77 tomas individuales. La banda decide el acompañamiento a partir de tu tonalidad, los acordes y el tempo elegidos. Los instrumentos están disponibles desde el primer inicio sin cuenta, complementos ni descarga adicional.

## Cómo practicar

1. En **Banda de jazz**, elige ii–V–I mayor, Jazz swing y Walking. Empieza con 60 BPM.
2. Elige **Escuchar** y pulsa **Tocar con la banda**. Localiza dónde vuelve el primer acorde.
3. Con **Tocar yo** se retira el bajo guía. Si pierdes el pulso, vuelve a Escuchar sin interrumpir a los demás músicos.
4. **Reto** atenúa el bajo al completar cada vuelta. En Windows, pulsa Espacio para marcar el primer tiempo al regresar. El reto usa tu pulsación para evaluar el cierre.
5. Para practicar improvisación, entra en **Ajustar mezcla** y activa **Diálogo de saxo**. Escucha dos compases y responde durante los dos siguientes. En la web el control está en Mezcla.

## Instrumentos y licencias

| Fuente y revisión exacta | Tomas | Licencia de sonido |
| --- | ---: | --- |
| [virtuosity_drums](https://github.com/sfzinstruments/virtuosity_drums/tree/9f04cf9a734527edfbb0a4eee1f674e45bbf71bc) | 20 | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| [SalamanderGrandPiano](https://github.com/sfzinstruments/SalamanderGrandPiano/tree/3382bf9496bba2486f5ab0de55a264d1dfc38404) | 22 | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) |
| [dsmolken.double-bass](https://github.com/sfzinstruments/dsmolken.double-bass/tree/c2985eb647109d2a8f30a70071e3e163339d7396) | 14 | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| [karoryfer.black-and-blue-basses](https://github.com/sfzinstruments/karoryfer.black-and-blue-basses/tree/6e7d674cdb41be7a54dbccb15472401ad01099b9) | 7 | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| [karoryfer.swirly-drums](https://github.com/sfzinstruments/karoryfer.swirly-drums/tree/c40dafe0011cb2e54c0c220ff0fa308a11fc60f5) | 9 | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| [karoryfer.weresax](https://github.com/sfzinstruments/karoryfer.weresax/tree/a4d756b21d2a573aca0d840cce7e71ba5effd4c6) | 5 | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |

Salamander Grand Piano V3, de Alexander Holm, con mapeo SFZ de kinwie. [Obra y licencia del autor](https://github.com/sfzinstruments/SalamanderGrandPiano/blob/3382bf9496bba2486f5ab0de55a264d1dfc38404/README.md). La selección usa dos intensidades en once notas, con la imagen estéreo de origen.

[Virtuosity Drums](https://versilian-studios.com/virtuosity-drums/) es una colaboración de Versilian Studios y Karoryfer con Austin McMahon en la batería. Se emplean golpes sueltos de bombo, caja, ride, campana y hi-hat. El contrabajo de D. Smolken se grabó en pizzicato. Black And Blue Basses, Swirly Drums y Weresax pertenecen al [catálogo libre de Karoryfer](https://shop.karoryfer.com/pages/free-samples). Las muestras conservan sus licencias. La licencia MIT de Pulso cubre el código.

Se adaptaron las tomas para mantener el conjunto dentro del límite de actualización. Se seleccionaron articulaciones, se ajustaron inicios y finales, canales y frecuencia de muestreo, se normalizaron picos y se aplicaron fundidos cortos antes de convertir a PCM firmado de 16 bits. Las muestras de bajo están a 32 kHz. El resto está a 48 kHz. El mezclador de Windows calcula en coma flotante y entrega estéreo a 48 kHz. La web utiliza la frecuencia que negocie el navegador. La ruta de monitorización en vivo, el afinador y las grabaciones siguen siendo independientes.

## Diagnóstico y pruebas

- En Windows, el secuenciador programa cada compás. La mezcla se ajusta con rampas y los cambios de tempo se aplican al siguiente pulso. La sala se comparte entre percusión y teclas. La compresión se aplica al bajo guía y los efectos de modulación y eco a las teclas y al saxo.
- Las voces guía se calculan sobre la progresión activa. Las extensiones opcionales en Windows sustituyen la quinta de los acordes compatibles. La web mantiene su propio arreglo de bajo y piano.
- La prueba de enlaces recorre cuatro formas, quince armaduras y 1.440 intervalos incluidos los cierres. Para repetir la prueba de veinte minutos de audio generado en memoria, desde la carpeta native usa PowerShell.

```powershell
$env:PULSO_LONG_AUDIO = "1"
cargo test --release --locked --bin pulso trio:: -- --nocapture --test-threads=1
```

El test de dispositivo silent_output_clock se ejecuta por separado y envía solo silencio. La latencia de un bajo real depende de los dispositivos de captura y reproducción.

## Formato del banco

En assets/trio, cada archivo PCM agrupa registros con cabecera de 12 bytes. Los primeros cuatro bytes guardan instrumento, nota MIDI central, variante y canales. Siguen dos enteros de 32 bits little endian con frecuencia y número de cuadros. Después va el PCM intercalado. Los nombres corresponden a la fuente antes del recorte. El orden es el de lectura de los archivos PCM por nombre.

| N.º | Banco | Archivo de origen |
| ---: | --- | --- |
| 1 | dsmolken.double-bass | `pizz/pizz_eb1_ma.wav` |
| 2 | dsmolken.double-bass | `pizz/pizz_eb1_pb.wav` |
| 3 | dsmolken.double-bass | `pizz/pizz_g1_ma.wav` |
| 4 | dsmolken.double-bass | `pizz/pizz_g1_pb.wav` |
| 5 | dsmolken.double-bass | `pizz/pizz_d2_ma.wav` |
| 6 | dsmolken.double-bass | `pizz/pizz_d2_pb.wav` |
| 7 | dsmolken.double-bass | `pizz/pizz_f2_ma.wav` |
| 8 | dsmolken.double-bass | `pizz/pizz_f2_pb.wav` |
| 9 | dsmolken.double-bass | `pizz/pizz_a2_ma.wav` |
| 10 | dsmolken.double-bass | `pizz/pizz_a2_pb.wav` |
| 11 | dsmolken.double-bass | `pizz/pizz_c3_ma.wav` |
| 12 | dsmolken.double-bass | `pizz/pizz_c3_pb.wav` |
| 13 | dsmolken.double-bass | `pizz/pizz_e3_ma.wav` |
| 14 | dsmolken.double-bass | `pizz/pizz_e3_pb.wav` |
| 15 | karoryfer.black-and-blue-basses | `Samples/darkblack/reg/darkblack_e2_mp_rr1.wav` |
| 16 | karoryfer.black-and-blue-basses | `Samples/darkblack/reg/darkblack_ab2_mp_rr1.wav` |
| 17 | karoryfer.black-and-blue-basses | `Samples/darkblack/reg/darkblack_c3_mp_rr1.wav` |
| 18 | karoryfer.black-and-blue-basses | `Samples/darkblack/reg/darkblack_e3_mp_rr1.wav` |
| 19 | karoryfer.black-and-blue-basses | `Samples/darkblack/reg/darkblack_ab3_mp_rr1.wav` |
| 20 | karoryfer.black-and-blue-basses | `Samples/darkblack/reg/darkblack_c4_mp_rr1.wav` |
| 21 | karoryfer.black-and-blue-basses | `Samples/darkblack/reg/darkblack_e4_mp_rr1.wav` |
| 22 | SalamanderGrandPiano | `Samples/C3v7.flac` |
| 23 | SalamanderGrandPiano | `Samples/C3v11.flac` |
| 24 | SalamanderGrandPiano | `Samples/D#3v7.flac` |
| 25 | SalamanderGrandPiano | `Samples/D#3v11.flac` |
| 26 | SalamanderGrandPiano | `Samples/F#3v7.flac` |
| 27 | SalamanderGrandPiano | `Samples/F#3v11.flac` |
| 28 | SalamanderGrandPiano | `Samples/A3v7.flac` |
| 29 | SalamanderGrandPiano | `Samples/A3v11.flac` |
| 30 | SalamanderGrandPiano | `Samples/C4v7.flac` |
| 31 | SalamanderGrandPiano | `Samples/C4v11.flac` |
| 32 | SalamanderGrandPiano | `Samples/D#4v7.flac` |
| 33 | SalamanderGrandPiano | `Samples/D#4v11.flac` |
| 34 | SalamanderGrandPiano | `Samples/F#4v7.flac` |
| 35 | SalamanderGrandPiano | `Samples/F#4v11.flac` |
| 36 | SalamanderGrandPiano | `Samples/A4v7.flac` |
| 37 | SalamanderGrandPiano | `Samples/A4v11.flac` |
| 38 | SalamanderGrandPiano | `Samples/C5v7.flac` |
| 39 | SalamanderGrandPiano | `Samples/C5v11.flac` |
| 40 | SalamanderGrandPiano | `Samples/D#5v7.flac` |
| 41 | SalamanderGrandPiano | `Samples/D#5v11.flac` |
| 42 | SalamanderGrandPiano | `Samples/F#5v7.flac` |
| 43 | SalamanderGrandPiano | `Samples/F#5v11.flac` |
| 44 | virtuosity_drums | `Samples/oh/kick/oh_kick_snon_vl2_rr2.flac` |
| 45 | virtuosity_drums | `Samples/oh/kick/oh_kick_snon_vl2_rr4.flac` |
| 46 | virtuosity_drums | `Samples/oh/kick/oh_kick_snon_vl3_rr3.flac` |
| 47 | virtuosity_drums | `Samples/oh/snare/oh_snare_center_vl9.flac` |
| 48 | virtuosity_drums | `Samples/oh/snare/oh_snare_center_vl14.flac` |
| 49 | virtuosity_drums | `Samples/oh/snare/oh_snare_center_vl19.flac` |
| 50 | virtuosity_drums | `Samples/oh/snare/oh_snare_center_vl25.flac` |
| 51 | virtuosity_drums | `Samples/oh/ride/oh_ride_ride_vl1_rr2.flac` |
| 52 | virtuosity_drums | `Samples/oh/ride/oh_ride_ride_vl1_rr3.flac` |
| 53 | virtuosity_drums | `Samples/oh/ride/oh_ride_ride_vl2_rr1.flac` |
| 54 | virtuosity_drums | `Samples/oh/ride/oh_ride_ride_vl2_rr4.flac` |
| 55 | virtuosity_drums | `Samples/oh/ride/oh_ride_bell_vl2_rr1.flac` |
| 56 | virtuosity_drums | `Samples/oh/ride/oh_ride_bell_vl2_rr2.flac` |
| 57 | virtuosity_drums | `Samples/oh/hh/oh_hh_closed_vl2_rr1.flac` |
| 58 | virtuosity_drums | `Samples/oh/hh/oh_hh_closed_vl2_rr4.flac` |
| 59 | virtuosity_drums | `Samples/oh/hh/oh_hh_closed_vl3_rr1.flac` |
| 60 | virtuosity_drums | `Samples/oh/hh/oh_hh_half_vl1_rr3.flac` |
| 61 | virtuosity_drums | `Samples/oh/hh/oh_hh_half_vl2_rr2.flac` |
| 62 | virtuosity_drums | `Samples/oh/hh/oh_hh_pedal_vl1_rr4.flac` |
| 63 | virtuosity_drums | `Samples/oh/hh/oh_hh_pedal_vl2_rr3.flac` |
| 64 | karoryfer.swirly-drums | `Samples/snare_main/snare_hit_vl5_rr2_top.wav` |
| 65 | karoryfer.swirly-drums | `Samples/snare_main/snare_hit_vl6_rr3_top.wav` |
| 66 | karoryfer.swirly-drums | `Samples/snare_main/snare_hit_vl8_rr1_top.wav` |
| 67 | karoryfer.swirly-drums | `Samples/snare_stir/stir_dl1_rr1.wav` |
| 68 | karoryfer.swirly-drums | `Samples/snare_stir/stir_dl1_skin_rr2.wav` |
| 69 | karoryfer.swirly-drums | `Samples/lbongo/lbongo_vl5_rr1.wav` |
| 70 | karoryfer.swirly-drums | `Samples/lbongo/lbongo_vl7_rr1.wav` |
| 71 | karoryfer.swirly-drums | `Samples/djembe/djembe_vl4_rr2.wav` |
| 72 | karoryfer.swirly-drums | `Samples/djembe/djembe_vl4_rr3.wav` |
| 73 | karoryfer.weresax | `Samples/alto/c3_p_rr1_dnm.wav` |
| 74 | karoryfer.weresax | `Samples/alto/e3_p_rr1_dnm.wav` |
| 75 | karoryfer.weresax | `Samples/alto/ab3_p_rr1_dnm.wav` |
| 76 | karoryfer.weresax | `Samples/alto/c4_p_rr1_dnm.wav` |
| 77 | karoryfer.weresax | `Samples/alto/e4_p_rr1_dnm.wav` |
