# Claude Desktop Buddy

Kleiner Pixel-Begleiter für Windows 11, der unten an der Taskleiste sitzt. Ab Version 2.0 nativ in Rust
(vorher Electron, siehe „Archiv“ unten).

Figuren: Mini-Claude (tippt auf einem Laptop, macht Kaffeepausen),
Kuschel (Koala, schläft beim Streicheln ein, auch seitlich am Fenster),
Mokka (Kaffeetasse, dampft, morgens und beim schnellen Tippen kräftiger),
Orangi (Kong-Strong-Dose, 0,25 l) und Monsti (Monster-Dose, 0,5 l), beide mit Gesicht, sprudeln beim schnellen Tippen.

## Version 2.0.14
- Geschenke landen nur noch in der Sammlung, das getragene Teil bleibt dran.
- Wetter kommt jetzt von DesktopFlora (Regen, Hagel, Schnee, Nebel); die eigene Wetterabfrage, der Ort und das Wetter-Schild sind weg.
- Rauch treibt mit dem Wind im Wetter-Spiel und weht weg, wenn die Maus nah vorbeifährt.
- Nachtmodus: Glut und Vape-LED leuchten im Dunkeln, die Figur gähnt öfter.
- Nass- und Kälte-Look: Glanz und herunterlaufende Tropfen bei Regen, Reif mit Glitzern bei Schnee und Kälte.
- Kleinere Setup-Datei, weniger Rechenlast in Ruhe und im Schlaf, Update-Anzeige mit Version, Neuem und Fortschritt.

## Version 2.0.13
- Regenschirm entfernt: kein Schirm mehr bei Regen, DesktopFlora-Regen oder im Wetter-Spiel. Im Wetter-Spiel wird die Figur jetzt nass und schüttelt sich.

## Version 2.0.12
- Neues Wetter-Spiel (Spielen → Wetter-Spiel): Um die Figur erscheint ein Feld, Schnee, Regen, Wind und Sonne lassen sich per Regler einstellen.
- Regler wie am Mischpult neben dem Feld; Klick aufs Symbol schaltet ein Wetter an oder aus, das × beendet das Spiel.
- Die Figur reagiert: Schirm bei Regen, Schneehaube und Schneehaufen, Zittern und Niesen bei Kälte, Sonnenbrille und Schmelzen bei Hitze, Regenbogen, Gewitter mit Blitz, Schräglage im Wind.

## Version 2.0.11
- Zubehör aussortiert: 32 Teile sind raus (u. a. Zahnstocher, Grillz, Bubble-Tea, Bett, Teddy, Kamin, Kühlschrank, Schal, Goldkette, Sturmfeuerzeug, Zauberhut, Tiara, Frosch, Quietscheente, Schnecke und acht Effekte).
- 20 Teile neu gezeichnet: Vape, Neon-Vape (jetzt mit eigenem Bild), XXL- und Gold-Joint, alle drei Kronen, Capybara, Aschenbecher, Shisha, Bong, die vier Dosen, Snus-Dose und Zigarettenschachtel.
- Gold-Umriss ist jetzt eine echte goldene Kontur mit wanderndem Glanz.
- Polarlicht als leuchtender Vorhang hinter der Figur, Rauchring-Profi bläst plastische Ringe und Ringketten.

## Version 2.0.10
- Programm-Symbol aus der Figur in der .exe: Startmenü, Windows-Einstellungen → Apps und Explorer zeigen Mini-Claude statt des leeren Standard-Symbols.
- Das Log notiert den Claude-Status (arbeitet, wartet, fertig) und Meldungen, ohne Inhalte aus der Sitzung.

## Version 2.0.9
- Claude ist fertig: die Figur hüpft hoch und freut sich, ohne Text.
- Siehst du die Figur gerade nicht (Vollbild oder 2 Minuten weg), kommt eine Windows-Meldung, wenn Claude fertig ist oder auf dich wartet (Verhalten, an).
- Tray-Symbol mit Punkt: blau, solange Claude arbeitet, orange, wenn Claude auf dich wartet.
- Das Einstellungsfenster hat in der Taskleiste das Symbol der Figur statt des leeren Standard-Symbols.
- Weiche Übergänge im Einstellungsfenster: Schalter gleiten, Karten werden beim Drüberfahren sanft heller.

## Version 2.0.8
- „Neu in Version“ auf der Startseite der Einstellungen zeigt die Neuerungen seit 2.0.

## Version 2.0.7
- Tray-Menü kurz: Einstellungen, Nicht stören, Update installieren (falls da), Beenden. Alles andere steht in den Einstellungen.
- Updates kommen nur noch aus den Rust-Releases (kein Ausweichen mehr auf das alte Vorab-Release).

## Version 2.0.6
- Nach einem Absturz startet der Buddy von selbst neu. Nicht, wenn er nach einem Absturz keine 2 Minuten lief (keine Endlosschleife); der Absturz steht im Log.
- Einstellungen: Farben bzw. Sorten und die zweite Figur stehen jeweils in einer Karte, die Optionen in Reihen unter dem Titel.
- Fehlt der Update-Schlüssel, hat seine Karte einen schmalen Warnstreifen links statt einer roten Linie zwischen den Karten.

## Version 2.0.5
- Sprüche und Fragen (Verhalten, aus): ohne sie zeigt die Figur nur noch „Claude ist fertig“, „Claude wartet auf dich“ und den Fokus-Timer, als Text ohne Emojis. Keine Gute-Nacht-, Pausen- oder Feierabend-Sprüche, keine Tagesbilanz in der Blase, keine Emoji-Blasen, keine Heißhunger-Blase, kein automatischer Wochenrückblick.

## Version 2.0.4
- Absturz beim Öffnen der Einstellungen (Rechtsklick, Klick aufs Tray-Symbol) behoben.

## Version 2.0.3
- Einstellungsfenster wieder im Design der Electron-Fassung: schwarz-weiß, Karten mit Rand, Schalter im Windows-11-Stil, Strich-Symbole in der Navigation.
- Startseite: Schnell-Kacheln (Füttern, Ball, Nicht stören), Fokus-Timer, „Heute am PC“, Abschnitt „Spielen“.
- Rechtsklick auf die Figur und Klick aufs Tray-Symbol öffnen die Einstellungen.
- Wochenrückblick (Statistik): Tasten, Zeit, Füttern, Streicheln, Ballkontakte und bester Tag der letzten 7 Tage.

## Version 2.0.2
- Das Eingabefeld für den Update-Schlüssel schnitt lange Schlüssel ab; jetzt wird der ganze Schlüssel gespeichert.
- Fest 60 Bilder pro Sekunde, solange Energiesparen aus ist.

## Version 2.0.1
- Updates mit dem richtigen Repository-Namen; fehlt der eigene Schlüssel, wird der aus der Electron-Fassung genommen.
- Figuren-Daten liegen jetzt lesbar in `rust/sprites/quelle/`.

## Version 2.0.0
- Neu gebaut in Rust: gleiches Aussehen, gleiche Funktionen, ein Bruchteil des Speichers. Eine einzelne .exe ist App und Installer.
- Umstieg als normales Update: Einstellungen, Sammlung, Statistik und Update-Schlüssel werden übernommen, die Electron-Fassung wird entfernt.
- Neu dabei: Schere, Stein, Papier über dem Kopf der Figur; Mund bewegt sich mit dem Mikrofon (nur Lautstärke).

## Version 1.71
- Fenster-Parkour (Verhalten, an): klettert ab und zu auf Fenster, läuft auf den Kanten, springt von Fenster zu Fenster, sitzt mit baumelnden Beinen; fällt herunter, wenn ein Fenster ruckartig weggeschoben wird, und landet auf einem Fenster darunter, wenn eins da ist.
- Claude-Code-Begleiter (Verhalten, an): liest nur, ob sich die Verlaufsdateien in `%USERPROFILE%\.claude\projects` ändern. Arbeitet Claude, tippt sie mit; ist Claude fertig (ab 20 s Arbeit), jubelt sie; wartet Claude auf eine Antwort oder Erlaubnis, winkt sie mit „?“.
- „Genauer mit Claude Code verbinden“ (Knopf unter Verhalten): trägt zwei Hooks in `~/.claude/settings.json` ein (Stop, Notification bei Erlaubnis-Fragen), die nur ein Wort an `~/.claude/claude-buddy.signal` anhängen. Eigene Hooks bleiben, Sicherung als `settings.json.buddy-backup`; „Trennen“ entfernt sie wieder. Ohne Verbindung fragt sie höchstens dreimal nach.
- Parkour: Ist ein Fenster zu hoch zum Springen, klettert sie an der freien Seite hoch und zieht sich oben drauf.
- Desktop aufräumen (Verhalten, an): mehr als 30 Dateien auf dem Desktop → fegt mit dem Besen und guckt vorwurfsvoll, höchstens alle 2 Stunden.
- Code: die Figur ist jetzt in 11 Dateien unter `src/figur/` aufgeteilt (vorher eine `renderer.js` mit 5.200 Zeilen).
- Zwei Figuren spielen zusammen (Figur → Zweite Figur): High-Five, Fangen, Snack teilen, Streit um einen Keks.
- Persönlichkeit: Spielen → verspielt, Streicheln und Füttern → gemütlich, Fokus, Tippen und Claude Code → fleißig. Ändert Leerlauf-Animationen, Lauftempo und Sprüche; verblasst täglich um 5 %. Anzeige unter Statistik.
- Wiedersehensfreude nach dem Entsperren oder Aufwachen: ab 10 Min. winken, ab 1 Std. entgegenlaufen und jubeln, ab 4 Std. mit Drehung und Herzregen.
- Saison-Teile (Feiertage & Wetter): Lichterkette (Dezember bis 6. Januar), Wunderkerze (Silvester ab 18 Uhr) und Feuerwerk um Mitternacht, Herzen am Valentinstag, Blumenkranz im Frühling, Sonnenblume im Sommer, Martinslaterne (1.–11. November abends).
- Laterne am Abend mit warmem Licht; morgens bis halb zehn Kaffeebecher, ab 22 Uhr Schlafmütze (abschaltbar).
- Mit DesktopFlora: Schirm bei Regen und Hagel, duckt sich bei Hagel, guckt bei Nebel verwirrt.
- Pendeln beim Ziehen wieder entfernt.

## Version 1.70
- Ziehen mit Gefühl: die Figur pendelt am Griffpunkt der Bewegung nach und schwingt beim Loslassen aus.
- Mit DesktopFlora (ab 0.50): schüttelt viel Schnee ab, freut sich über Blätter und Blüten, schaut hoch, wenn es anfängt zu schneien. DesktopFlora meldet das über `%LOCALAPPDATA%\\DesktopFlora\\figures.json`.

## Version 1.69
- Mit DesktopFlora: Schnee liegt nur noch auf der Figur (mit Hut), nicht auf einem unsichtbaren Viereck um sie herum. Der Umriss steht im Fenstertitel (`[flora-surface x,y,w,h]`); braucht DesktopFlora 0.49 oder neuer.

## Version 1.68
- Monsti hat alle Monster-Ultra-Sorten (17): White, Paradise, Rosá, Fiesta Mango, Gold, Watermelon, Violet, Red, Blue, Black, Peachy Keen, Strawberry Dreams, Fantasy Ruby Red, Sunrise, Vice Guava, Blue Hawaiian, Wild Passion.
- Orangi hat die echten Kong-Strong-Sorten: Urban Classic, Sugar Free, Colossus Zero Sugar, Light, Zero Watermelon, Zero Sugar Quitte, Zero Sugar Lychee, Citrus Sugar Free, mit passender Schrift auf dem Etikett.
- Kong-Strong-Dose besser zu erkennen: kräftigerer Kontrast, leicht in der Sortenfarbe getönt.
- Bei den Dosen heißt es „Sorte“ statt „Farbe“; alte Farb-Einstellungen werden zur passenden Sorte.
- Sorten werden mit `python3 tools/cans.py` erzeugt.

## Version 1.67.1
- Fokus-Timer läuft nach einem Neustart weiter; Restzeit zählt im Einstellungsfenster live mit.
- Gold-Teile lassen sich im Album wieder auf normale Farbe stellen.
- Wasserglas sitzt jetzt bei allen Figuren an der Hand.

## Version 1.67
- Symbole statt Text: statt Sprechblasen zeigt die Figur nur ein kleines Zeichen (☕, 🌙, 💾 …), abschaltbar unter Verhalten.
- Feiner: ruhigeres Atmen, natürlicheres Blinzeln, die Augen wandern sanft zur Maus und schauen sonst geradeaus.
- Bitte nicht stören automatisch: in Meetings und im Vollbild ganz still.
- Fokus-Timer (25 + 5 Minuten, nach 4 Runden 15): Startseite oder Tray-Menü; kleiner Ring zeigt die Zeit.
- Trinken-Erinnerung: alle 1–2 Stunden hebt sie still ein Glas Wasser.
- Tagesbilanz als Karte mit Balken (Start, Statistik, Tray-Menü).
- 7 neue Teile: Pilzhut, Kochmütze, Rentiergeweih, Glöckchen-Halsband, Mini-Eule ✦, Schnecke, Mini-Schneemann.
- Ganz selten bringt das Geschenk ein schon gesammeltes Teil in Gold.
- Update-Status mit „zuletzt geprüft“ und „Update hat geklappt“.
- Fehlerbericht per Klick (System & Updates).

## Version 1.66
- Ruhiger: neuer Schalter „Wie lebhaft“ (Ruhig, Normal, Lebhaft), Standard ist Ruhig – macht nur ab und zu etwas Kleines (umschauen, zwinkern, gähnen), keine Tänze, Sprünge oder Glühbirne.
- Nachdenk-Punkte nur noch kurz, wenn Claude nach vorne kommt, statt die ganze Zeit.
- Viel weniger Rechenzeit: fertig gemalte Teile werden zwischengespeichert statt jedes Bild Punkt für Punkt neu gemalt (gemessen rund 60 % weniger).
- Tray-Menü wurde seit 1.65 alle 3 Sekunden neu gebaut – behoben; Tagesbilanz-Minuten werden nur alle 5 Minuten gespeichert.
- Bei kleinen Aktionen und beim Tippen 30 statt 60 Bilder pro Sekunde.

## Version 1.65
- Reagiert aufs Programm im Vordergrund: Brille beim Coden, Lesebrille und Stift im Büro, Popcorn bei Videos, wippt mit Noten bei Musik, Controller beim Spielen („Gewonnen?“ danach), „…“-Blase im Chat, in Meetings leise und winkt nur, winkt Claude zu.
- Reagiert auf die Zeit am PC: streckt sich nach 1 Stunde, gähnt nach 2, fragt nach 3 „Pause?“; nach Mitternacht Schlafmütze und „Ab ins Bett!“; ab 20 Uhr eine kurze Tagesbilanz (auf Wunsch auch als Meldung).
- Maus: erschrickt, wenn sie schnell vorbeisaust, freut sich mit Herz, wenn sie kurz auf ihr ruht; bei sehr häufigem Fensterwechsel „Wo warst du gerade?“.
- „Commit nicht vergessen!“ nach langem Coden.
- Alles einzeln abschaltbar unter Verhalten → Reagiert auf dich; das Programm wird nur am Fenstertitel erkannt, gespeichert werden nur die Minuten je Art für die Tagesbilanz von heute.

## Version 1.64
- 9 neue Teile: Zauberhut, Blumenkranz, Diadem ✦, Perlenkette, Blumenkette, Mini-Pinguin, Mini-Frosch, Goldfisch im Glas, Quietscheente.
- Geschenk auspacken: das Teil springt groß aus dem Päckchen, mit Lichtstrahlen, Schein und Funken (golden bei seltenen Teilen); Päckchen wieder in den richtigen Farben.
- Begleiter machen mit: hüpfen beim Jubeln, schlafen mit ein (Katze, Capybara, neue Tiere), Capybara gähnt ab und zu, der Teddy kippt um.
- Licht nach Tageszeit: morgens leicht golden, abends warm, nachts kühler; nachts steht eine kleine Lampe am Bett.
- Reaktionen aufs Arbeiten: Schweißtropfen bei sehr schnellem Tippen, Freude nach langer Pause („Da bist du ja wieder!“).
- Dunkler Modus der Einstellungen durchgesehen: fehlende Teile gut erkennbar, Goldrahmen und Balken angepasst.
- Schnellerer Start: die fein gezeichneten Teile sind gepackt (Datei rund 64 KB kleiner) und werden erst bei Bedarf entpackt.

## Version 1.63.1
- Release-Fehler behoben: der Klick-Test öffnete seine Testseite unter Windows mit einer ungültigen Adresse und brach dadurch seit 1.54 jedes Release ab.

## Version 1.63
- Weihnachtsbaum: Lichterkette blinkt wieder; Goldbarren funkeln wieder (seit dem Neuzeichnen kaputt).
- Capybara: keine doppelte Orange mehr auf dem Kopf.
- Schlauch der Mini-Shisha ruhig und durchgehend wie der Mund-Schlauch.
- Begleiter stehen mit weichem Bodenschatten neben der Figur.
- Decke beim Schlafen mit runden Ecken und gewelltem Saum.
- Album: seltene Teile mit goldenem Rahmen, Fortschrittsbalken, „Neu“ am zuletzt bekommenen Teil, Häkchen am getragenen Teil, Kacheln heben sich beim Überfahren leicht an.

## Version 1.62.1
- Shisha-Schlauch ruhiger: gleichmäßiger dunkler Schlauch mit einer durchgehenden Glanzlinie, ohne Streifen und Ringe.

## Version 1.62
- Zigarette in allen 9 Längen fein neu gezeichnet (Korkfilter mit Sprenkeln, Papier, Asche, Glut), brennt weiter sichtbar ab.
- Joint-Krone ✦, Grillz und Schal (gestrickt, mit Fransen, passt sich weiter der Körperbreite an) neu gezeichnet.
- Shisha-Schlauch durchgehend statt gepunktet, mit Glanzlinie und Ringen.
- Damit sind alle Teile mit eigenem Bild neu und fein gezeichnet.

## Version 1.61
- Orangen-Dose ✦, Limetten-Dose ✦ und schwarze Energydose ✦ fein neu gezeichnet (Silberrand, Lasche, Glanzstreifen, Frucht bzw. grüner Blitz).
- Bett neu: Holzpfosten, Matratze, kariertes Laken und Füße, steht jetzt hinter der Figur; Kissen und Decke beim Schlafen ebenfalls neu.
- Bett auch in der Vorschau der Einstellungen sichtbar.

## Version 1.60
- 33 weitere Teile fein neu gezeichnet: Zigarren, Zigarillo, Slim, Diamant-Zigarette, Selbstgedrehte, Joints, Pfeifen, Vapes, Zahnstocher, Nasenspray, Kamin, Kühlschrank, Weihnachtsbaum, Aschenbecher, Shisha, Bong, Energydose, Snus-Dose, Kippenschachtel, Sturmfeuerzeug, Goldbarren.
- Glut, LED und Öffnen (Kühlschrank, Snus, Schachtel, Feuerzeug) funktionieren wie vorher.
- Vorschau in den Einstellungen schneidet Begleiter und Mund-Teile nicht mehr ab.

## Version 1.59
- Krone, Goldkrone, schlichte Goldkrone, Goldkette, Capybara, Katze, Drink, Bubble-Tea, Mini-Teddy und beide Geschenk-Päckchen neu und fein gezeichnet (3-mal so viele Bildpunkte, eigene Farben, Glanzlichter).
- Album zeigt die neuen Teile in voller Auflösung; Getränk in der Vorschau wird nicht mehr abgeschnitten.

## Version 1.58
- Zubehör feiner schattiert: Glanzkante, Schattenkante und Verlauf auf Bildpunkt-Ebene, Glanzpunkte an Ecken.
- Einstellungen zeichnen Figur und Zubehör so fein wie die App (vorher grobe Klötze).
- Album-Kacheln zeigen das Teil selbst groß statt einer winzigen Figur.
- Schal passt sich der Körperbreite an (bei Mini-Claude kein „Bonbon“ mehr).
- Einstellungen aufgeräumt: Schalter ohne Ein/Aus-Text, kompakte Neuigkeiten, ruhigere Karten und Kacheln.

## Version 1.57.1
- Igel neu und fein gezeichnet nach Vorlage (44 × 42 Raster): Stacheln in 3 Tönen mit Schichten und Spitzen nach hinten, Kopf mit Verlauf,
  Schnauze mit Schatten, Nase mit Glanz, Lächeln, Bäckchen, Bauch mit Schatten, Pfötchen mit Zehen.

## Version 1.57
- Neue Figur: Stachel (Igel) mit Stacheln rundherum, Licht und Schatten; Farbvarianten färben nur die Stacheln. Lieblingsessen: Apfel.
- Kronkorken-System entfernt (Kronkorken, Laden, Tagesaufgaben, Sets, Serie). Das Album unter Zubehör zeigt fehlende Teile weiter als Schatten.

## Version 1.56
- Zubehör wird beim Hochrechnen mit Scale2x/Scale3x vergrößert: schräge Kanten und Rundungen glatt statt treppig (alle 58 Teile aus „besser machen“).
- Leuchtschein der Effekte additiv (heller, weicher), jetzt auch für Flammen, Rauchringe und Konfetti.

## Version 1.55
- 30 Teile entfernt (Teile-Check): Clean Cappy, Clean Beanie, Bandana, Kippa, Ski-Brille, Kautabak, Hantel, Stuhl, Sitzsack, Hängematte,
  Plüsch-Hase, Heizkörper, Thermoskanne, Schneekugel, Geldbeutel, Spiegel-Sonnenbrille, Fliege, Medaille, Kopfhörer, Snapback,
  Wikingerhelm, Cowboyhut, Controller, Eis am Stiel, Plüsch-Dino, Pfandkiste, Kaktus, Licht von oben, Beanie mit Goldkette, Heiligenschein.
- Alle Zubehör-Teile bekommen automatisch Licht (oben/links) und Schatten (unten/rechts); Funkel-Partikel mit weichem Leuchtschein.
- Sets angepasst: Raucherecke, Shisha-Lounge, Haustiere, Winter, Gold.

## Version 1.54
- Adventskalender und seine 13 eigenen Teile entfernt (vorher vorhandene Teile bleiben im täglichen Geschenk).
- Belohnungen: Kronkorken für 3 Tagesaufgaben (1000 Tasten, 3× streicheln, Geschenk öffnen; je 5), fertige Sets (20), Serie
  (jeder 7. Tag am Stück: goldenes Päckchen + 10) und alles gesammelt (15 je Geschenk). Laden: fehlende Teile für 30 ◉ (selten 100 ◉).
- Sammelalbum unter Zubehör: fehlende Teile als Schatten mit Preis, Sets mit Fortschritt; Startseite zeigt Kronkorken, Serie, Aufgaben.
- Neuer Platz Hals: Schal, Fliege, Medaille, Goldkette ✦ (sitzt unter den Augen, passt sich jeder Figur an).
- Koala und Tasse mit Licht und Schatten.
- Fehler-Test (`test/klicks.js`) läuft jetzt vor jedem Release automatisch mit.

## Version 1.53
- Fix Geschenk: Lage wird jedes Bild neu bestimmt – immer direkt neben der Figur, im sichtbaren Fensterbereich, nie über der Figur
  (vorher blieb es liegen, wenn die Figur weglief, oder landete am Rand außerhalb des Fensters). Mindestgröße ca. 12 px,
  Trefferfläche mindestens 28 × 28 px.
- Neuer Fehler-Test `npm run test:app`: 130 Fälle (alle Figuren, Größen 30–300 %, normales und goldenes Geschenk) prüfen Figur im
  Fenster, Figur greifbar, Geschenk sichtbar/anklickbar – auch nachdem die Figur an den linken oder rechten Rand gelaufen ist.
- 10 neue Teile im täglichen Geschenk: Kopfhörer, Snapback, Wikingerhelm, Cowboyhut, Gaming-Controller (wackelt beim Tippen),
  Eis am Stiel, Mini-Katze (rollt sich beim Schlafen ein), Plüsch-Dino, Pfandkiste, Kaktus.

## Version 1.52
- Adventskalender nach deiner Auswahl: raus sind Thermoskanne, Lichterkette, Plätzchen-Teller, Ohrenwärmer, Schlitten, Heiße Schokolade;
  neu sind Rentier, Schneeball (Hand), Mini-Pinguin, Geschenkstapel, Mini-Kong im Weihnachtslook.
- Türchen 21: Überraschung – ein seltenes ✦-Teil, das noch fehlt.

## Version 1.51
- Adventskalender (1.–24. Dezember): 24 durcheinander nummerierte Türchen auf der Startseite der Einstellungen, dazu ein Eintrag
  im Taskleisten-Menü. Jedes Türchen gibt ein Teil und zieht es gleich an; Verpasstes bis 31.12. nachholen.
- 16 neue Teile nur aus dem Kalender: Weihnachtsmütze, Zuckerstange, Lebkuchenmann, Nikolaus-Stiefel, Rentier-Geweih, Elfenmütze,
  Glühwein-Tasse, Kerze (flackert), Lichterkette (Effekt, blinkt), Plätzchen-Teller, Ohrenwärmer, Schlitten, Glöckchen,
  Mini-Schneemann, Heiße Schokolade (dampft), Stern. Dazu vorhandene Teile wie Kamin, Schneekugel, Frost; am 24. Goldener Heiligenschein.
- Heiligabend ab 17 Uhr: Schnee-Abend.
- Fix: geschenkte Spiegelbrille landet auf dem Kopf (vorher als Effekt).

## Version 1.50
- Schärfe bei Windows-Anzeigeskalierung: Zeichenfläche in echter Bildschirmauflösung (devicePixelRatio), Pixel-Logik rechnet in
  echten Bildschirmpixeln; Wechsel auf einen Bildschirm mit anderer Skalierung wird erkannt.

## Version 1.49
- Größe Variante B: große Dosen wieder 1:1 bei 100 % (Kong 82 px, Monster 102 px), Klein-Version bei 70 % genau 1:1
  (Schrift ab 70 % lesbar); Größe wächst ohne Sprung (80 % klein < 90 % groß).
- Nicht ganzzahlige Größen (110 %, 130 % …): erst ganzzahlig hart vergrößern, dann weich auf Zielgröße – alle Pixel gleich breit.
- Dosen kippeln statt Ärmchen: beim Winken, Jubeln, Tanzen, Hüpfen und leicht beim Tippen.
- Fenster 300 px breit (mal Größe), Figur hält Abstand zum Rand: Zubehör wird nicht mehr abgeschnitten.
- Feste Abstände bei Aktionen und Zubehör (Handy, Selfie, Zeitung, Drink, Geldbeutel, Wecker, Denkblase, Kamin, Kippen …) wachsen mit.
- Rechenzeit: scharf gerechnete Bilder werden höchstens alle 40 ms neu berechnet, kleine feste Teile nur einmal angelegt.
- Aufgeräumt: Code für Schweben, Rutschen, Schleim, Hasensprung, Verblassen und Rekord-Tanz entfernt (gehörte zu entfernten Figuren).
- Einstellungen: Vorschau zeigt unter 90 % die Klein-Version der Dose.
- Bildvergleich-Test: `npm run test:bilder` malt 79 Bilder (alle Figuren, Farben, Größen, mit Zubehör) und vergleicht sie mit
  gespeicherten Bildern (`-- --neu` speichert neue).

## Version 1.48
- Kein Größensprung zwischen 80 und 90 %: große Dosen jetzt genauso groß wie die Klein-Version (Kong ~100 px, Monster ~127 px bei 100 %).
- Klein-Dosen etwas breiter: Buchstaben berühren den Rand nicht mehr.
- Zubehör an Dosen: Tastatur beim Tippen unten vor der Dose (hochgerechnet), Regenschirm mittig darüber, Becher mit Abstand;
  Kaffeedampf, Kautabak, Snus, Shisha-Schlauch, Osterei usw. werden mit hochgerechnet.
- Einstellungen: Vorschau mit gewählter Farbe (auch Mini-Claude, Koala, Tasse) und Größen im selben Verhältnis wie in der App.
- Zwei Figuren gleichzeitig mit Klein-Version und Sorten geprüft.
- Feierabend-Gruß nur, wenn die Figur schon vor 18 Uhr lief.

## Version 1.47
- Dosen bis 80 % als Klein-Version: gleiche Aufteilung wie groß (Sorte im Band, KONG | STRONG, Punkte; Kralle, MONSTER, ENERGY),
  aber mit gröberen Pixeln und Schrift 3 x 5 – bei 60 % genau 1:1 Pixel und lesbar, bei 70/80 % scharf vergrößert.
- Große Dosen ab 90 % wieder 1:1 (Kong 82 px, Monster 102 px bei 100 %).

## Version 1.46
- Größe in 10er-Schritten (10–300 %), Regler, Strg + Mausrad und eigene Eingabe.
- Alle Figuren einheitlich: bei gleicher Größe etwa gleich hoch (ca. 72–80 px bei 100 %; vorher Tasse 42, Koala 57, Claude 60, Kong 82, Monster 102 px).
  Alle Figuren werden intern auf dieselbe Auflösung gebracht, dadurch gleich scharf bei jeder Größe und Zubehör überall gleich groß.

## Version 1.45
- Mini-Claude mit Licht und Schatten; Farbvarianten verschieben helle und dunkle Töne unterschiedlich (wirkt nicht mehr einfarbig),
  Gold glänzt, Mitternacht funkelt mit kleinen Sternen.
- Größen rasten auf scharfe Stufen ein (33, 50, 67, 83, 100, 133, 150 … 300 %), auch mit Strg + Mausrad; alte Zwischengrößen werden angepasst.
- Weichere Landung mit kleinem Nachfedern.
- Bei kleinen Größen wird das scharfe Dosenbild höchstens alle 40 ms neu gerechnet (spart Rechenzeit).
- „Neu in Version …“ einmal nach jedem Update auf der Startseite der Einstellungen.
- Dosen: Dosenturm (alle 300 Tasten eine leere Dose mehr, bis 6, jeden Tag neu), Doppelklick zerdrückt die Dose kurz („Knack!“),
  Feierabend ab 18 Uhr einmal am Tag mit „Pssst … Feierabend!“ (andere Figuren jubeln).
- Neue Teile: Spiegel-Sonnenbrille (Kopf, mit wandernder Spiegelung), Kühlbox (Begleiter; Dosen schlafen darin), Effekt „Frost & Eis“.

## Version 1.44
- Figuren aufgeräumt: nur noch Mini-Claude, Kuschel, Mokka, Kong Strong und Monster (Boo, Frosti, Axo entfernt).
- Farben bei jeder Figur geprüft und korrigiert. Bei den Dosen ist jede Farbe eine eigene Sorte:
  Kong Strong Orange / Berry / Lime / Grape / Pink / Gold / Zero,
  Monster Ultra White / Ultra Blue / Classic (schwarz-grün) / Ultra Violet / Ultra Rosa / Ultra Gold / Ultra Black.
  Mokka behält braunen Kaffee, Boo-Fix entfällt mit Boo.
- Kong Strong: fette, gut lesbare Schrift (KONG / STRONG, Sorte im Band); Zigarette & Co. am rechten Dosenrand statt über der Schrift.
- Kaffeebecher an den Dosen in richtiger Größe und mit Abstand; Vorschau im Einstellungsfenster zeigt Sorte und Zubehör richtig groß.
- Kleine Größen (z. B. 60 %): fein gezeichnete Figuren werden jetzt scharf auf klare Pixel gerechnet statt verwaschen.
- Kein Abtauchen unter den Bildschirmrand mehr (Versteck-Animation entfernt).
- Dosen-Animationen: Kondenstropfen laufen herunter, die Lasche springt beim Erschrecken/Freuen auf (mit Sprudel).
- Tests: `npm test` prüft Figuren, Farben, Sorten und Zubehör-Größen; läuft vor jedem Release automatisch.
- Aufgeräumt: Reste von Panda, Hase, Greif-Hand, Bambus, Karotte und Fisch entfernt.

## Version 1.43
- Dosen größer und plastischer: Kong Strong 33 x 82 px, Monster 42 x 102 px (Kong 80 % der Monster-Höhe).
  Stärkere Zylinder-Schattierung (dunkle Ränder, Glanzstreifen, Reflexkante), größere Augen (5 x 5) wie bei Mini-Claude.
- Kong Strong: größere Schrift (ORANGE, KONG / STRONG), längere Schrift-Streifen, mehr Punkte-Raster.

## Version 1.42
- 1.42.1: Bugfix Größen: Zubehör (Zigarette, Hüte, Essen, Begleiter, Rauch) ist jetzt bei jeder Figur gleich groß;
  vorher wirkte es an den fein gezeichneten Dosen dreimal zu klein. Kleine Größen (z. B. 60 %) werden sauberer verkleinert.
- 1.42.1: Monster wie das echte Ultra White: weiße Dose mit silbergrauer Kralle statt schwarzer.
- Dosen pixelgenau in echter Bildschirmgröße (kein Runterskalieren mehr, dadurch scharf):
  Monsti 34 x 84 px (0,5 l), Orangi 27 x 67 px (0,25 l, 80 %), passend zu den Tieren (ca. 66–72 px).
- Kong Strong neu aufgebaut: ORANGE-Band, zwei getrennte Schrift-Streifen KONG / STRONG, Punkte-Raster, Alu-Glanz.
- Monster: Kralle wie im Logo, Augen frei darüber, MONSTER / ENERGY darunter.

## Version 1.41
- Pando und Rotti entfernt.
- Monsti und Orangi neu gezeichnet: saubere Dosen-Schattierung, neuer Deckel.
- 1.41.1: maßstabsgetreu: Monsti ist eine 0,5-l-Dose (66 x 168 mm) im Ultra-White-Look mit silberner Kralle,
  Orangi die schlanke 0,25-l-Dose (53 x 134 mm) und damit 80 % so hoch.
- 1.41.2: beide Dosen realistisch: hochauflösend mit Licht gerendert (Alu-Deckel und -Hals, Lack, Glanzstreifen)
  und auf Pixel heruntergerechnet.
- 1.41.3: Monster-Kralle wie im Logo: drei dunkle, zerrissene Schlitze mit M-Haken oben.

## Version 1.40
- 1.40.3: Hopsi und Blip entfernt, Figurengrößen angeglichen.
- Hand: Drink mit Eis (Schluck ab und zu, Eis funkelt). Begleiter: Capybara (chillt, manchmal mit Orange auf dem Kopf),
  Schwarze Energydose ✦.

## Version 1.39
- Mini-Spiele auf der Start-Seite: Schere, Stein, Papier gegen die Figur (Schnick, Schnack, Schnuck in einer
  Sprechblase, Spielstand wird gemerkt) und Korbwerfen (Ball per Ziehen in den Korb werfen, die Figur wirft mit,
  Spielstand Du : Buddy, Konfetti bei Treffern).

## Version 1.38
- Neue Figur: Orangi (schlanke silberne Orangen-Dose mit Banderole, Punkte-Raster und Metallglanz, eigenes Zeichen, sprudelt beim Tippen).
- Legendäre Begleiter ✦: Orangen-Dose und Limetten-Dose (trinkt daraus, danach hyper). Neu: Mini-Weihnachtsbaum (blinkt).
- Neuer Platz „Hand“: Geldbeutel (ab und zu aufmachen und Geld zählen).
- Interaktion: Kitzeln (Maus schnell über der Figur hin und her), Fangen spielen (an/aus unter Verhalten),
  Verstecken hinter der Taskleiste (anklicken: erwischt!), Begrüßung morgens und nach dem Entsperren, Feierabend abends.
- Neue Animationen: Liegestütze, Moonwalk, Breakdance, Handstand, Purzelbaum, Schattenboxen, Selfie mit Blitz,
  Handy, Zeitung lesen, Pupsen, Rülpsen nach dem Essen.

## Version 1.37
- Neuer Name: Claude Desktop Buddy. Einstellungen, Sammlung und Autostart bleiben erhalten.

## Version 1.36
- Neue Mund-Teile: Sherlock-Pfeife, XXL-Vape (doppelte Wolke), Nasenspray (an die Nase, große Augen, Schütteln,
  blauer Glitzer), Shisha-Schlauch (hängt bis zum Boden, dicke Wolke). Selten ✦: XXL-Joint, Joint mit Goldpapier
  (goldener Rauch), Zigarre mit Goldring, Zigarre XXL (raucht wie ein Schornstein), Diamant-Zigarette (funkelnder
  Rauch), Goldener Zahnstocher.

## Version 1.35
- Füttern: 16 neue Essen (Döner, Pizza, Burger, Pommes, Taco, Brezel, Nudeln, Donut, Eis, Croissant, Pfannkuchen,
  Schokolade, Muffin, Wassermelone, Banane, Popcorn), doppelt so groß mit hellem Schein. Danach Freudentanz, viele
  Herzen und Funkeln. Jede Figur hat ein Lieblingsessen (kommt öfter, mit Konfetti). Melone: spuckt Kerne,
  Banane: Schale bleibt kurz liegen, Popcorn: fliegt beim Essen herum.

## Version 1.34
- Neues Einstellungsfenster im Windows-11-Stil (schwarz-weiß, folgt hell/dunkel): Figur, Zubehör mit Vorschau,
  Verhalten, Rauchen, Feiertage & Wetter, Statistik, System & Updates. Das Tray-Menü ist jetzt klein:
  Füttern, Ball, Erinnerung, Nicht stören, Einstellungen, Beenden.
- Linksklick aufs Symbol öffnet das Fenster auf der Start-Seite (Füttern, Ball, Nicht stören, Erinnerung und
  Wecker, Beenden). Rechtsklick auf die Figur öffnet es ebenfalls; Rechtsklick aufs Symbol zeigt das kleine Menü.
- Zubehör aufgeräumt. Neu am Kopf: Clean Cappy, Clean Beanie, Bandana, Kippa, Ski-Brille, Beanie mit Goldkette ✦,
  schlichte Goldkrone ✦, goldener Heiligenschein ✦.
- Neue Begleiter: Bubble-Tea, Mini-Bett, Mini-Teddy, Hantel, Stuhl, Sitzsack, Kamin, Mini-Kühlschrank, Hängematte,
  Plüsch-Hase, Heizkörper, Thermoskanne mit Tee, Schneekugel (er sitzt drin), Goldbarren ✦.
- Neue Effekte: Goldstaub, Glitzer-Funkeln, Schneeflocken, Warmer Atem, Kuschel-Schimmer, Sternenkreis, Lichtkugeln,
  Frost-Glitzer, Goldener Schatten, Licht von oben, Gold-Umriss ✦, Diamant-Funkeln ✦, Polarlicht ✦, Kristall-Splitter ✦.

## Was sie kann
- Menü „Rauchen“: raucht von selbst an/aus, wie oft (selten/normal/oft), Zigarette brennt ab an/aus,
  Joint & Bong-Effekt (rote Augen, Heißhunger) an/aus.
- Neue Effekte: Rauchring-Profi (perfekte Ringe, einer fliegt durch den anderen), Rauch-Aura ✦; neuer Hut: Joint-Krone ✦.
- Sitzt unten rechts an der Taskleiste. Gedrückt halten und ziehen setzt sie um, der Platz wird gemerkt.
  Mit „Schwerkraft“ aus bleibt sie überall stehen, wo du sie hinziehst (oben, Mitte, unten).
- Schaut zum Mauszeiger, tippt mit, wenn du tippst, bewegt den Mund zum Mikrofon (optional).
- Klick: Hüpfer. Doppelklick: großer Sprung. Streicheln (Maus hin und her): Herzen.
  Oder rechte Maustaste gedrückt halten und über die Figur reiben (danach öffnet sich kein Menü).
  Festhalten: zappelt. Aus großer Höhe fallen lassen: kurz schwindelig.
  Figuren mit Armen: Klick auf einen Arm winkt mit diesem Arm, ruht der Zeiger auf ihr, reckt sie die Arme hoch.
- Feste Rangfolge, damit sich nichts vermischt: Festhalten > Reaktion > Sprung > Schlaf > Mittippen
  > Mikrofon > Streicheln > Leerlauf.
- Leerlauf: gähnen, strecken, putzen, picken, schütteln, watscheln, umschauen, Pilz, Ideen-Glühbirne;
  Mini-Claude winkt, zwinkert und tanzt (auch nach 3 Minuten Tippen am Stück).
- Schlaf: Zzz, Schnarchblase.
- Akku: in Ruhe 15, im Schlaf 8 Bilder pro Sekunde, im Akkubetrieb höchstens 30. Keine GPU-Nutzung,
  nur 2 Prozesse (Grafik und Netzwerk im Hauptprozess), unnötige Chromium-Dienste aus.
- Energiesparmodus in Stufen (Bewegung / Ruhe / Schlaf in Bildern pro Sekunde):
  Leicht 30 / 10 / 5 · Mittel 20 / 6 / 3, niedrige Priorität, Zwischenspeicher wird geleert ·
  Hart 10 / 2 / 1, niedrigste Priorität, Mikrofon aus, keine Leerlauf-Animationen und Effekte,
  Augen folgen nicht, Zeiger und Fenster werden nur noch selten abgefragt.
- Animationen mit Stauchen und Strecken beim Springen und Landen, Drehung zum Mauszeiger,
  leuchtende Tasten beim Mittippen, Atmen im Schlaf, Strecken beim Aufwachen.
- Tippzähler oben im Menü: heute, Woche (pro Tag), gesamt und Rekord (nur die Anzahl, nicht welche Tasten).
- Mini-Claude denkt mit (drei Punkte), wenn ein Claude-Fenster vorne ist.
- Extras: Weihnachtsmütze im Dezember, Partyhut an Silvester/Neujahr und am Geburtstag (mit Konfetti),
  Wetter für deinen Ort (Schirm, Sonnenbrille, Regen, Schnee, Temperatur; Daten von Open-Meteo).
  Regen und Schnee zeigt sie nur, wenn wirklich etwas fällt (gemessener Niederschlag der letzten 15 Minuten),
  alle 15 Minuten aktualisiert. Wetter-Schild mit Symbol, Temperatur und Regenrisiko in Prozent; im Menü dazu
  gefühlte Temperatur und Wind.
- Begrüßung beim Start, Doppelklick aufs Symbol holt die Figur zurück.
- Reaktionen: erschrickt bei sehr schnellem Tippen, wird schwindelig bei Klick-Spam,
  jubelt nach 10 Minuten konzentriertem Tippen, wird traurig, wenn sie lange nicht beachtet wird.
- Müde und Schlaf nur nach längerer Pause (tagsüber 6 / 12 Minuten, abends 4 / 7 Minuten).
- Nicht stören: 1 Stunde schlafen und auf nichts reagieren.
- Erinnerung / Wecker im Menü: in 5 bis 60 Minuten, eigene Minuten oder eine Uhrzeit. Dann klingelt die Figur
  mit Glocke und hüpft (bis du draufklickst, höchstens 30 s), und am Symbol erscheint eine Windows-Meldung.
- Werfen: schnell ziehen und loslassen, die Figur fliegt, prallt an den Bildschirmrändern ab und bleibt dort, wo sie landet.
  Frosti rutscht danach auf dem Bauch weiter.
- Tageszeit: morgens nach dem Aufwachen ein Winken, mittags ab und zu ein Nickerchen, abends öfter Gähnen,
  nachts schläft sie mit Schlafmütze. Nach über 10 Minuten Pause: Willkommen zurück.
- Fenster: Wird ein Fenster nah an der Figur verschoben, schaut sie hin; schiebt es sich über sie, erschrickt sie.
- Auf Fenster setzen (im Menü einschalten): Figur an den Rahmen eines Fensters ziehen, z. B. beim Claude-Fenster.
  Oben (auch auf den Ecken) sitzt sie, links und rechts hält sie sich seitlich fest, unten hängt sie dran.
  Sie fährt mit, wenn du das Fenster verschiebst oder größer ziehst, und fällt runter, wenn es zugeht oder minimiert wird.
  Beim Ziehen hört sie über einem Fensterrand auf zu zappeln: dann einfach loslassen.
- Springt auf das aktive Fenster (im Menü einschalten): ab und zu hüpft sie auf das Fenster, in dem du gerade arbeitest,
  bleibt ein paar Minuten oben und springt dann wieder nach Hause.
- Läuft herum (im Menü einschalten): ab und zu ein Stück an der Taskleiste (oder auf dem Fenster) entlang und wieder zurück.
- Füttern (im Menü): der Snack ploppt mit Funkeln über ihr auf und segelt im Bogen herunter, sie schaut hoch und
  schnappt ihn mit einem Hüpfer, isst ihn in drei Bissen (mit Krümeln) und freut sich. Frosti bekommt Fisch,
  die anderen Apfel oder Keks.
- Spielzeit im Menü: wie lange ihr schon zusammen verbracht habt (Stunden und Minuten, heute und insgesamt,
  seit dem ersten Start), mit Zeit-Abzeichen von 1 bis 10.000 Stunden.
- Neuer Tipp-Rekord: Jubel mit Konfetti (Axo feiert doppelt und tanzt).
- Abklatschen: Zeiger auf ihr ruhen lassen, bis sie die Arme hochreckt, dann klicken.
- Mausrad über der Figur: sie dreht sich einmal im Kreis. Zeiger zweimal um sie kreisen lassen: ihr wird schwindelig.
- Neue Leerlauf-Aktionen für alle: Niesen (mit Staubwolke) und Pirouette.
- Ball zum Spielen (im Menü): die Figur jagt den Ball, schießt ihn weg, köpft ihn hoch oder bringt ihn nach Hause.
  Ball festhalten und werfen, oder anklicken, um ihn hochzuspielen (fünfmal in der Luft halten: Jubel).
  Nach einer Minute ohne Spiel räumt sie ihn weg.
- Anschleichen: Ruht der Zeiger in ihrer Nähe am Boden, schleicht sie sich heran und springt drauf.
- Zweite Figur (im Menü wählbar oder aus): beide schauen sich an, winken sich zu und schauen hin, wenn die andere hüpft.
- Laune (abschaltbar): Füttern, Streicheln, Abklatschen und Spielen machen fröhlich, ohne Beachtung sinkt sie langsam.
  Steht im Menü; traurig ist sie öfter betrübt, überglücklich tanzt sie mehr.
- Pausen-Erinnerung (abschaltbar): nach 60 Minuten Tippen am Stück streckt sie sich und hält ein „Pause?“-Schild hoch.
- Abzeichen bei 1.000 bis 1 Million Tastendrücken mit Medaille und Konfetti, Liste im Tippzähler-Menü.
- Ist ein Download fertig, hüpft sie kurz vor Freude.
- Neue Datei auf dem Desktop: sie erschrickt kurz und schaut mit der Lupe nach.
- Schnee im Winter (abschaltbar): Dezember bis Februar ist jeder dritte Tag ein Schneetag (bei echtem Schneewetter
  sowieso). Schnee bleibt auf der Taskleiste und auf dem Fenster liegen, sie baut einen Schneemann und bekommt
  eine kleine Schneehaube.
- Tägliches Geschenk: jeden Tag ein Päckchen neben ihr, Klick packt es aus. Zubehör für vier Plätze, die sich
  kombinieren lassen (Aussehen → Zubehör):
  - Kopf: Krone, Zauberhut, Zylinder, Heiligenschein, Teufelshörner, Piratenhut, Cowboyhut, Wikingerhelm,
    Propellermütze, Katzenohren, Sternen-Haarreif, Ninja-Stirnband, Drachenhörner, Einhorn-Horn, Hexenhut,
    Punk-Iro, Samurai-Helm, Buddy-Snapback, Fischerhut
  - Mund: Zigarette, Joint, Zigarre, Zigarillo, Selbstgedrehte (Tabakfusseln), Slim-Zigarette, Pfeife, Vape,
    bunte Einweg-Vape (farbige Wolke), Kautabak (dicke Backe, spuckt), Grillz (Goldzähne blitzen beim Grinsen), Zahnstocher. Glut-Teile haben zwei feine, verschnörkelte Rauchfäden.
    Die Zigarette brennt ab (ca. 6 Minuten, jeder Zug kürzt sie), wird ausgedrückt und mit dem Feuerzeug neu angezündet.
    Nach dem Joint: rote, müde Augen und kurz darauf Heißhunger (Denkblase mit Keks, Füttern stillt ihn). Figuren mit Armen halten Zigarette & Co. in der Hand.
    Klick auf die Figur: Hand zum Mund, Zug mit halb geschlossenen Augen (Glut/LED leuchtet auf), Hand runter,
    dann ausatmen: ein Rauchstrahl, der nach vorne zieht, aufsteigt und zerfließt (manchmal mit Rauchring),
    bzw. eine dicke Vape-Wolke (mit gelegentlichem Husten). Ab und zu auch von selbst und meistens nach einem Sturz.
  - Begleiter: Kuschelkissen (hinter ihr), Skateboard (unter ihr), Teddy (neben ihr), Aschenbecher (neben ihr:
    Asche wird dort abgeklopft, ausgedrückte Kippen sammeln sich), Mini-Shisha (zieht am Schlauch, es blubbert, dicke Wolke),
    Mini-Bong (blubbert, Wolke, rote Augen), Energydose (trinkt, danach kurz hyper), Snus-Dose (Beutel unter die Lippe),
    Kippenschachtel (geht beim Neu-Anzünden auf), Sturmfeuerzeug (klappt auf, Flamme). Klick auf die Figur ohne Mund-Teil benutzt den Begleiter.
  - Effekt: Heldenumhang
  - selten im goldenen Päckchen (jedes 10. sicher): Goldkrone, Diamant-Diadem, Neon-Vape (wechselnde LED),
    Engelsflügel, Regenbogen-Glitzer, Flammen-Aura, Blitz-Aura
  Selbst gewähltes Zubehör geht vor Feiertags-Hüten.
- Eigener Name (Aussehen → Name geben): steht oben im Menü, am Taskleisten-Symbol und als Schild über der Figur,
  wenn der Zeiger auf ihr ruht.
- Wochenrückblick: Sonntagabend (oder bis Mittwoch nachgeholt) eine Meldung mit Tasten, gemeinsamer Zeit,
  Füttern, Streicheln, Ballkontakten und dem besten Tag; jederzeit unter Spielzeit → Wochenrückblick.
- Farbvarianten unter Aussehen: Original, Blau, Grün, Lila, Rosa, Gold, Mitternacht (auch für die zweite Figur).
- Spielzeit im Menü: wie oft gefüttert, gestreichelt, abgeklatscht, geworfen und mit dem Ball gespielt wurde,
  mit eigenen Abzeichen (Sterne) und Feier.
- Sitzt sie auf einem Fenster: Schütteln lässt sie herunterpurzeln, beim Minimieren springt sie ab und läuft nach Hause,
  schnelles Verschieben genießt sie.
- Stabiler und sparsamer: abgestürzte oder hängende Figur wird neu geladen, Posen werden zwischengespeichert,
  das Fehler-Log wird automatisch gekürzt.
- Eigenheiten: Boo wird beim Anklicken durchsichtig und verblasst
  ab und zu, Hopsi macht Freudensprünge, alle hüpfen ab und zu vor Freude.
- Ostern (Hasenohren, Osterei) und Halloween (Kürbis, Fledermäuse am Abend), abschaltbar unter Extras.
- Vollbild-Spiele und -Videos: wird ausgeblendet (abschaltbar).
- Läuft zusammen mit TranslucentTB (durchsichtige Taskleiste): Fährt der Zeiger über die Figur, holt sie sich
  wieder nach vorne, damit sie sich auch direkt nach einem Klick auf die Taskleiste anfassen und ziehen lässt.

## Menü
Links- oder Rechtsklick auf das Symbol unten rechts in der Taskleiste, oder Rechtsklick auf die Figur:
- oben: Name und Laune, Füttern, Ball, Erinnerung / Wecker, Nicht stören
- Tippzähler (heute, Woche, gesamt, Rekord, Abzeichen) und Spielzeit
- Aussehen: Figur, zweite Figur, Farbe, Größe (10 bis 300 %, eigene Werte, Strg + Mausrad), Feiertage und Wetter
- Verhalten: Laufen, Schwerkraft, auf Fenster setzen / springen, Mittippen, Mikrofon, Pausen-Erinnerung, Laune
- System: Energiesparmodus, Vollbild, Autostart, Figur zurückholen, Fehler-Log
- Updates, Beenden

Läuft der Update-Schlüssel bald ab (oder ist abgelaufen), steht ganz oben im Menü ein Hinweis.

## Installieren
`Claude-Buddy-Setup-<version>.exe` aus dem neuesten Release starten. Beim ersten Mal zeigt Windows
„Der Computer wurde durch Windows geschützt“: **Weitere Informationen → Trotzdem ausführen**
(die App ist nicht signiert).

## Automatische Updates (privates Repo)
1. github.com → Profilbild → **Settings → Developer settings → Personal access tokens → Fine-grained tokens → Generate new token**
2. Name: `Claude Buddy`, Ablaufdatum nach Wunsch
3. **Repository access → Only select repositories → `claude-buddy`**
4. **Permissions → Repository permissions → Contents → Read-only**
5. **Generate token**, Schlüssel kopieren (`github_pat_…`)
6. In der App: Menü → **Updates → Update-Schlüssel eingeben …** → einfügen → OK

Hattest du schon einen Schlüssel für `peak`: dort unter **Edit → Repository access** `claude-buddy` hinzufügen.

Der Schlüssel wird mit Windows-Verschlüsselung gespeichert, bleibt auch nach Updates erhalten und kann nur lesen.
Die App prüft beim Start und alle 4 Stunden, lädt neue Versionen im Hintergrund
und installiert sie beim Beenden (oder sofort per „Neu starten und installieren“).

## Neue Version veröffentlichen
Versionsnummer in `rust/windows/Cargo.toml` erhöhen und pushen. Dann unter Actions → **Rust** → **Run workflow**
„veroeffentlichen“ anhaken: der Workflow `.github/workflows/rust.yml` prüft, baut auf Windows und erstellt das Release
(`Claude-Desktop-Buddy-Setup-<Version>.exe` und `latest.yml`).

## Entwickeln
Code in `rust/`: `core` (Figur, Verhalten, Zeichnen; läuft und testet auch unter Linux) und `windows` (Fenster, Tray,
Einstellungen, Installer). Plan und Stand: `docs/RUST-PLAN.md`.
```
cd rust
cargo test --release -p buddy-core
cargo build --release -p buddy-windows
```

Figuren und Zubehör stehen als lesbares JSON in `rust/sprites/quelle/` (Aufbau und Ablauf dort in `LIESMICH.md`).

## Archiv: Electron-Fassung
Bis Version 1.71 war die App in Electron gebaut. Der Code liegt in `archiv/electron/` (letzte veröffentlichte Fassung:
Release-Tag `v1.71.0`) und wird für nichts mehr gebraucht: auch die Figuren-Daten stehen jetzt in Rust.
