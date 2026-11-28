# Knoxec Sharing Technology

[English](SHARING.md) | **Nederlands**

Knoxec Sharing Technology is de manier waarop Observer notities van de ene computer naar de andere stuurt, op hetzelfde netwerk. Er is geen server en geen account. Alleen wie de code kent, kan lezen wat je stuurt.

Het is gebouwd met gepubliceerde, goed onderzochte cryptografie (SPAKE2 en ChaCha20-Poly1305) via open-source bibliotheken. Knoxec heeft geen eigen versleuteling bedacht. Het ontwerp volgt [Magic Wormhole](https://github.com/magic-wormhole/magic-wormhole), een programma om bestanden door te sturen dat op dezelfde manier werkt. De code staat in [core/src/share.rs](../core/src/share.rs).

## Kort

- Je notities gaan rechtstreeks van jouw computer naar die van de ontvanger. Er zit geen server tussen.
- Iemand op dezelfde wifi die al het verkeer opneemt, ziet onleesbare bytes. Hij kan de notities niet lezen en kan de code achteraf ook niet uit die opname halen.
- Wie de code probeert te raden, krijgt in totaal drie pogingen. Daarna stopt het delen.
- Audio wordt nooit gedeeld. Het volledige transcript en je eigen notities gaan alleen mee als je ze aanvinkt.

## Stap voor stap

1. Je klikt op Delen. Observer maakt een code zoals `47-382915`. De eerste twee cijfers zijn een kanaalnummer, de laatste zes zijn het geheim. Zeg de code hardop tegen de ontvanger of toon je scherm.
2. Ongeveer elke seconde roept jouw computer op het lokale netwerk om: "Observer, kanaal 47, poort 50123". Meer staat er niet in. Geen titel, geen naam, geen stukje van het geheim.
3. De ontvanger klikt op Ontvangen en typt de code in. Zijn Observer luistert naar kanaal 47 en maakt verbinding met jouw computer. Blokkeert het netwerk dat omroepen, dan typt de ontvanger het adres in dat onder jouw code staat.
4. Beide computers doen SPAKE2 met de volledige code als wachtwoord. Elke kant stuurt één bericht. Gebruikten ze dezelfde code, dan hebben ze daarna allebei dezelfde sleutel. Zo niet, dan verschillen de sleutels en komt er niets door. De berichten zien er willekeurig uit. Wie ze opneemt, kan er achteraf geen gok mee controleren. Daarom SPAKE2: als Observer de code gewoon met een hash in een sleutel omzette, kon iemand met een opname alle miljoen codes in een seconde uitproberen.
5. Uit die sleutel maakt elke kant twee sleutels, één per richting.
6. De ontvanger begint en stuurt een kort bericht, versleuteld met zijn sleutel. Daarmee bewijst hij dat hij de code kent. Pas dan stuurt jouw computer de notities.
7. De notities zijn versleuteld en beveiligd tegen wijzigingen met ChaCha20-Poly1305. Verandert iemand onderweg ook maar één bit, dan weigert de ontvanger alles met "De ontvangen gegevens zijn beschadigd of gewijzigd."
8. De ontvanger bevestigt, ook versleuteld, dat alles aangekomen is. Op jouw scherm staat dan "Verstuurd".

## Grenzen

- Eén ontvanger per code. Na één geslaagde overdracht stopt het delen.
- Drie foute pogingen, dan stopt het delen. Alles wat verbinding maakt met een foute code telt mee, en je krijgt na elke poging een waarschuwing.
- Tien minuten, dan stopt het delen.
- Hoogstens 64 MB per keer.

Iemand op je netwerk die de code niet hoorde, ziet wel het kanaalnummer, maar moet de zes geheime cijfers nog raden. Met drie pogingen is dat een kans van 3 op 1.000.000, en jij ziet de waarschuwingen.

## Wat iemand op het netwerk kan zien

- dat een computer met Observer aan het delen is, met een kanaalnummer en een poort
- de IP-adressen van beide computers
- ongeveer hoeveel versleutelde gegevens er gingen, en wanneer

Hij ziet niet de titel, de inhoud, namen of het geheime deel van de code.

## Na het ontvangen

De notities komen in de bibliotheek van de ontvanger en worden versleuteld bewaard, net als zijn eigen notities. Gebruikt de ontvanger Observer in een andere taal, dan vertaalt zijn eigen taalmodel de notities op zijn eigen computer. Daarvoor wordt niets verstuurd. Citaten en het transcript blijven in de oorspronkelijke taal.

## Waartegen het niet beschermt

- Wie de code hoort of ziet, kan de notities ophalen als hij sneller is dan de persoon voor wie ze bedoeld zijn. Zeg de code dus hardop of toon je scherm, en zet hem niet in een groepschat. Staat er "Verstuurd" op je scherm maar kreeg je vriend niets, dan heeft iemand anders ze opgehaald.
- Malware op een van beide computers. Versleuteling beschermt de weg tussen de twee computers, niet de computers zelf.
- Delen tussen verschillende netwerken. Er is bewust geen omweg via het internet. Schermt de wifi toestellen van elkaar af (vaak op school), gebruik dan een hotspot van je gsm.

## Tests

De tests in `core/src/share.rs` controleren dat:

- de juiste code de notities doorstuurt, en foute codes geteld worden
- drie foute codes het delen stoppen
- gewijzigde gegevens geweigerd worden
- het omroepbericht alleen het kanaal en de poort bevat
- rommel en halverwege stoppen goed afgehandeld worden

Uitvoeren met `cargo test -p scribe_core --lib share`.

## Technische details

- Sleuteluitwisseling: SPAKE2 over Ed25519, symmetrische modus, identiteit `observer-share-v1` (Rust-crate `spake2` 0.4)
- Eén sleutel per richting: SHA-256 over een vast label, de richting en de gedeelde sleutel
- Versleuteling: ChaCha20-Poly1305 met een willekeurige nonce van 12 bytes per bericht (Rust-crate `chacha20poly1305` 0.11)
- Verbinding: TCP, begint met `OBSV1`, elk bericht met zijn lengte ervoor
- Omroepen: UDP-broadcast op poort 47321, tekst `OBSERVER1 <kanaal> <poort>`

## Een probleem gevonden?

In [SECURITY.md](../SECURITY.md) staat hoe je het meldt.
