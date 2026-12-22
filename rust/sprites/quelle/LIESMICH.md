# Figuren-Quelle

Hier liegen alle Figuren als lesbares JSON. `rust/core/build.rs` packt sie beim Bauen zu `figures.bin`.

- `index.json`: alle Varianten in Reihenfolge (`key` wie `claude:blau`, Ordner, Farbe bzw. Sorte).
- `<figur>/figur.json`: was alle Farben gemeinsam haben: Größe, Posen (`frames`, je Zeile ein Text, ein Zeichen pro
  Bildpunkt, `.` = leer), Augen, Anker für Zubehör, Eigenschaften (`flags`) und Zubehör-Bilder (`props`).
  `-klein` ist die Klein-Version der Dosen (bis 80 %).
- `<figur>/<farbe>.json`: Farbtabellen (`palette` für die Figur, `propPalette` fürs Zubehör) und nur, was bei dieser
  Farbe anders ist (`flags`, einzelne `frames`, z. B. die Schrift auf den Dosen).

Nach einer Änderung:

```
cd rust
cargo test --release -p buddy-core                 # zeigt, welche Bilder sich geändert haben
cargo run --release -p buddy-core --example bilder -- bilder.png   # ansehen
NEUE_REFS=1 cargo test --release -p buddy-core     # gewollt? Prüfbilder neu schreiben
```
