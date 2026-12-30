# Simboli ACEI

Simboli SVG del quadro luminoso e del banco di manovra, disegnati per Rusty Rails. Il significato operativo è spiegato in [INSTRUZIONI_ACEI.md](../docs/INSTRUZIONI_ACEI.md).

Sono una **prima serie**: disegni originali ispirati alla simbologia descritta nelle fonti, non riproduzioni certificate di un impianto o di un costruttore.

## Convenzioni

- **Un file per stato**, con nome `ente-stato.svg`.
- **Formato**: 120 × 90 per il quadro, 90 × 90 per il banco (tabulatore 164 × 90).
- **Lampeggio**: animazione SVG con periodo di 1 secondo. Dove le animazioni non sono supportate, la lampada appare accesa fissa.
- **Testi** (`1-II`, `D 5`, `12`): esempi, da sostituire nell'applicazione.
- **Orientamento**: segnali per treni verso destra, deviatoio con punta a sinistra. Le altre varianti si ottengono per simmetria.

| Colore | Codice | Uso |
| --- | --- | --- |
| Spento | `#55554f` | Lampada spenta |
| Bianco | `#fff3b8` | Bloccamento, registrazione, controllo normale |
| Rosso | `#ff2b1c` | Occupazione, via impedita, punto origine bloccato |
| Verde | `#1fc92b` | Via libera |
| Giallo | `#ffc21a` | Avviso di via impedita |
| Blu | `#2f9bff` | Controllo rovescio, barriere aperte, segnale di avvio |
| Fondo | `#cbcbc6` | Tessera |

## Quadro luminoso

| Simbolo | File | Descrizione |
| :---: | --- | --- |
| <img src="quadro/annuncio-treno-acceso.svg" width="90" alt=""> | [`annuncio-treno-acceso.svg`](quadro/annuncio-treno-acceso.svg) | Annuncio treno: treno in avvicinamento |
| <img src="quadro/annuncio-treno-spento.svg" width="90" alt=""> | [`annuncio-treno-spento.svg`](quadro/annuncio-treno-spento.svg) | Annuncio treno a riposo |
| <img src="quadro/blocco-libero.svg" width="90" alt=""> | [`blocco-libero.svg`](quadro/blocco-libero.svg) | Sezione di blocco libera, senso orientato verso destra |
| <img src="quadro/blocco-occupato.svg" width="90" alt=""> | [`blocco-occupato.svg`](quadro/blocco-occupato.svg) | Sezione di blocco occupata o guasta, senso orientato verso destra |
| <img src="quadro/cdb-bloccato.svg" width="90" alt=""> | [`cdb-bloccato.svg`](quadro/cdb-bloccato.svg) | Circuito di binario bloccato da un itinerario: striscia bianca |
| <img src="quadro/cdb-libero.svg" width="90" alt=""> | [`cdb-libero.svg`](quadro/cdb-libero.svg) | Circuito di binario libero: striscia spenta |
| <img src="quadro/cdb-occupato.svg" width="90" alt=""> | [`cdb-occupato.svg`](quadro/cdb-occupato.svg) | Circuito di binario occupato o guasto: striscia rossa |
| <img src="quadro/deviatoio-normale.svg" width="90" alt=""> | [`deviatoio-normale.svg`](quadro/deviatoio-normale.svg) | Deviatoio bloccato con controllo in posizione normale |
| <img src="quadro/deviatoio-occupato-senza-controllo.svg" width="90" alt=""> | [`deviatoio-occupato-senza-controllo.svg`](quadro/deviatoio-occupato-senza-controllo.svg) | Deviatoio con circuito occupato e senza controllo: tratto lampeggiante rosso |
| <img src="quadro/deviatoio-occupato.svg" width="90" alt=""> | [`deviatoio-occupato.svg`](quadro/deviatoio-occupato.svg) | Deviatoio in posizione normale con circuito di binario occupato |
| <img src="quadro/deviatoio-riposo.svg" width="90" alt=""> | [`deviatoio-riposo.svg`](quadro/deviatoio-riposo.svg) | Deviatoio non interessato da itinerari: strisce spente |
| <img src="quadro/deviatoio-rovescio.svg" width="90" alt=""> | [`deviatoio-rovescio.svg`](quadro/deviatoio-rovescio.svg) | Deviatoio bloccato con controllo in posizione rovescia |
| <img src="quadro/deviatoio-senza-controllo.svg" width="90" alt=""> | [`deviatoio-senza-controllo.svg`](quadro/deviatoio-senza-controllo.svg) | Deviatoio bloccato senza controllo: tratto lampeggiante bianco |
| <img src="quadro/intallonabilita-anormale.svg" width="90" alt=""> | [`intallonabilita-anormale.svg`](quadro/intallonabilita-anormale.svg) | Deviatoio intallonabile a comando: anormalità, luce lampeggiante |
| <img src="quadro/intallonabilita-attiva.svg" width="90" alt=""> | [`intallonabilita-attiva.svg`](quadro/intallonabilita-attiva.svg) | Deviatoio intallonabile a comando: intallonabilità in atto |
| <img src="quadro/intallonabilita-non-attiva.svg" width="90" alt=""> | [`intallonabilita-non-attiva.svg`](quadro/intallonabilita-non-attiva.svg) | Deviatoio intallonabile a comando: intallonabilità non in atto |
| <img src="quadro/paraurti.svg" width="90" alt=""> | [`paraurti.svg`](quadro/paraurti.svg) | Paraurti: termine di un binario tronco |
| <img src="quadro/pl-aperto.svg" width="90" alt=""> | [`pl-aperto.svg`](quadro/pl-aperto.svg) | Passaggio a livello con controllo di barriere aperte |
| <img src="quadro/pl-chiuso.svg" width="90" alt=""> | [`pl-chiuso.svg`](quadro/pl-chiuso.svg) | Passaggio a livello con controllo di barriere chiuse |
| <img src="quadro/pl-senza-controllo.svg" width="90" alt=""> | [`pl-senza-controllo.svg`](quadro/pl-senza-controllo.svg) | Passaggio a livello senza controllo di chiusura: luce lampeggiante |
| <img src="quadro/scudetto-bianco-lampeggiante.svg" width="90" alt=""> | [`scudetto-bianco-lampeggiante.svg`](quadro/scudetto-bianco-lampeggiante.svg) | Scudetto di punto di linea: luce bianca lampeggiante |
| <img src="quadro/scudetto-bianco.svg" width="90" alt=""> | [`scudetto-bianco.svg`](quadro/scudetto-bianco.svg) | Scudetto di punto di linea: luce bianca fissa |
| <img src="quadro/scudetto-rosso-lampeggiante.svg" width="90" alt=""> | [`scudetto-rosso-lampeggiante.svg`](quadro/scudetto-rosso-lampeggiante.svg) | Scudetto di punto di linea: luce rossa lampeggiante |
| <img src="quadro/scudetto-rosso.svg" width="90" alt=""> | [`scudetto-rosso.svg`](quadro/scudetto-rosso.svg) | Scudetto di punto di linea: luce rossa fissa |
| <img src="quadro/scudetto-spento.svg" width="90" alt=""> | [`scudetto-spento.svg`](quadro/scudetto-spento.svg) | Scudetto di punto di linea: spento |
| <img src="quadro/scudetto-stazione.svg" width="90" alt=""> | [`scudetto-stazione.svg`](quadro/scudetto-stazione.svg) | Scudetto di punto di stazione, con numero romano |
| <img src="quadro/segnale-1-luce-rosso.svg" width="90" alt=""> | [`segnale-1-luce-rosso.svg`](quadro/segnale-1-luce-rosso.svg) | Segnale a una luce disposto a via impedita |
| <img src="quadro/segnale-2-luci-giallo-lampeggiante.svg" width="90" alt=""> | [`segnale-2-luci-giallo-lampeggiante.svg`](quadro/segnale-2-luci-giallo-lampeggiante.svg) | Segnale a due luci: giallo lampeggiante |
| <img src="quadro/segnale-2-luci-giallo-verde-lampeggianti.svg" width="90" alt=""> | [`segnale-2-luci-giallo-verde-lampeggianti.svg`](quadro/segnale-2-luci-giallo-verde-lampeggianti.svg) | Segnale a due luci: giallo e verde lampeggianti insieme |
| <img src="quadro/segnale-2-luci-giallo-verde.svg" width="90" alt=""> | [`segnale-2-luci-giallo-verde.svg`](quadro/segnale-2-luci-giallo-verde.svg) | Segnale a due luci: giallo e verde fissi |
| <img src="quadro/segnale-2-luci-giallo.svg" width="90" alt=""> | [`segnale-2-luci-giallo.svg`](quadro/segnale-2-luci-giallo.svg) | Segnale a due luci: giallo |
| <img src="quadro/segnale-2-luci-rosso-giallo.svg" width="90" alt=""> | [`segnale-2-luci-rosso-giallo.svg`](quadro/segnale-2-luci-rosso-giallo.svg) | Segnale a due luci: rosso e giallo |
| <img src="quadro/segnale-2-luci-rosso-verde.svg" width="90" alt=""> | [`segnale-2-luci-rosso-verde.svg`](quadro/segnale-2-luci-rosso-verde.svg) | Segnale a due luci: rosso e verde |
| <img src="quadro/segnale-2-luci-rosso.svg" width="90" alt=""> | [`segnale-2-luci-rosso.svg`](quadro/segnale-2-luci-rosso.svg) | Segnale a due luci disposto a via impedita |
| <img src="quadro/segnale-2-luci-verde.svg" width="90" alt=""> | [`segnale-2-luci-verde.svg`](quadro/segnale-2-luci-verde.svg) | Segnale a due luci: verde |
| <img src="quadro/segnale-3-luci-rosso-giallo-giallo.svg" width="90" alt=""> | [`segnale-3-luci-rosso-giallo-giallo.svg`](quadro/segnale-3-luci-rosso-giallo-giallo.svg) | Segnale a tre luci: rosso e due gialli |
| <img src="quadro/segnale-avanzamento-attivo.svg" width="90" alt=""> | [`segnale-avanzamento-attivo.svg`](quadro/segnale-avanzamento-attivo.svg) | Segnale di protezione a via impedita con segnale di avanzamento attivo |
| <img src="quadro/segnale-avanzamento-lampeggiante.svg" width="90" alt=""> | [`segnale-avanzamento-lampeggiante.svg`](quadro/segnale-avanzamento-lampeggiante.svg) | Segnale di protezione a via impedita con segnale di avanzamento a luci lampeggianti |
| <img src="quadro/segnale-avanzamento-spento.svg" width="90" alt=""> | [`segnale-avanzamento-spento.svg`](quadro/segnale-avanzamento-spento.svg) | Segnale di protezione con segnale di avanzamento spento |
| <img src="quadro/segnale-avvio-attivo.svg" width="90" alt=""> | [`segnale-avvio-attivo.svg`](quadro/segnale-avvio-attivo.svg) | Segnale di partenza a via impedita con segnale di avvio a luci blu fisse |
| <img src="quadro/segnale-avvio-lampeggiante.svg" width="90" alt=""> | [`segnale-avvio-lampeggiante.svg`](quadro/segnale-avvio-lampeggiante.svg) | Segnale di partenza a via impedita con segnale di avvio a luci blu lampeggianti |
| <img src="quadro/segnale-avviso-giallo.svg" width="90" alt=""> | [`segnale-avviso-giallo.svg`](quadro/segnale-avviso-giallo.svg) | Segnale di avviso isolato: avviso di via impedita |
| <img src="quadro/segnale-avviso-verde.svg" width="90" alt=""> | [`segnale-avviso-verde.svg`](quadro/segnale-avviso-verde.svg) | Segnale di avviso isolato: avviso di via libera |
| <img src="quadro/segnale-partenza-condizioni.svg" width="90" alt=""> | [`segnale-partenza-condizioni.svg`](quadro/segnale-partenza-condizioni.svg) | Segnale di partenza a via libera con spia delle condizioni accesa |
| <img src="quadro/segnale-partenza-tb.svg" width="90" alt=""> | [`segnale-partenza-tb.svg`](quadro/segnale-partenza-tb.svg) | Segnale di partenza a via impedita con spia lampeggiante per azionamento del Tb |
| <img src="quadro/segnale-spento.svg" width="90" alt=""> | [`segnale-spento.svg`](quadro/segnale-spento.svg) | Segnale spento: manca il controllo |
| <img src="quadro/segnale-vela-quadra-1-luce-rosso.svg" width="90" alt=""> | [`segnale-vela-quadra-1-luce-rosso.svg`](quadro/segnale-vela-quadra-1-luce-rosso.svg) | Segnale a vela quadra (a destra del binario), una luce: rosso |
| <img src="quadro/segnale-vela-quadra-2-luci-giallo-lampeggiante.svg" width="90" alt=""> | [`segnale-vela-quadra-2-luci-giallo-lampeggiante.svg`](quadro/segnale-vela-quadra-2-luci-giallo-lampeggiante.svg) | Segnale a vela quadra (a destra del binario), due luci: giallo lampeggiante |
| <img src="quadro/segnale-vela-quadra-2-luci-giallo-verde-lampeggianti.svg" width="90" alt=""> | [`segnale-vela-quadra-2-luci-giallo-verde-lampeggianti.svg`](quadro/segnale-vela-quadra-2-luci-giallo-verde-lampeggianti.svg) | Segnale a vela quadra (a destra del binario), due luci: giallo e verde lampeggianti insieme |
| <img src="quadro/segnale-vela-quadra-2-luci-giallo-verde.svg" width="90" alt=""> | [`segnale-vela-quadra-2-luci-giallo-verde.svg`](quadro/segnale-vela-quadra-2-luci-giallo-verde.svg) | Segnale a vela quadra (a destra del binario), due luci: giallo e verde fissi |
| <img src="quadro/segnale-vela-quadra-2-luci-giallo.svg" width="90" alt=""> | [`segnale-vela-quadra-2-luci-giallo.svg`](quadro/segnale-vela-quadra-2-luci-giallo.svg) | Segnale a vela quadra (a destra del binario), due luci: giallo |
| <img src="quadro/segnale-vela-quadra-2-luci-rosso-giallo.svg" width="90" alt=""> | [`segnale-vela-quadra-2-luci-rosso-giallo.svg`](quadro/segnale-vela-quadra-2-luci-rosso-giallo.svg) | Segnale a vela quadra (a destra del binario), due luci: rosso e giallo |
| <img src="quadro/segnale-vela-quadra-2-luci-rosso-verde.svg" width="90" alt=""> | [`segnale-vela-quadra-2-luci-rosso-verde.svg`](quadro/segnale-vela-quadra-2-luci-rosso-verde.svg) | Segnale a vela quadra (a destra del binario), due luci: rosso e verde |
| <img src="quadro/segnale-vela-quadra-2-luci-rosso.svg" width="90" alt=""> | [`segnale-vela-quadra-2-luci-rosso.svg`](quadro/segnale-vela-quadra-2-luci-rosso.svg) | Segnale a vela quadra (a destra del binario), due luci: rosso |
| <img src="quadro/segnale-vela-quadra-2-luci-verde.svg" width="90" alt=""> | [`segnale-vela-quadra-2-luci-verde.svg`](quadro/segnale-vela-quadra-2-luci-verde.svg) | Segnale a vela quadra (a destra del binario), due luci: verde |
| <img src="quadro/segnale-vela-quadra-3-luci-rosso-giallo-giallo.svg" width="90" alt=""> | [`segnale-vela-quadra-3-luci-rosso-giallo-giallo.svg`](quadro/segnale-vela-quadra-3-luci-rosso-giallo-giallo.svg) | Segnale a vela quadra (a destra del binario), tre luci: rosso e due gialli |
| <img src="quadro/segnale-vela-quadra-spento.svg" width="90" alt=""> | [`segnale-vela-quadra-spento.svg`](quadro/segnale-vela-quadra-spento.svg) | Segnale a vela quadra (a destra del binario), due luci: spento, manca il controllo |

## Banco di manovra

| Simbolo | File | Descrizione |
| :---: | --- | --- |
| <img src="banco/lampade-n-r.svg" width="90" alt=""> | [`lampade-n-r.svg`](banco/lampade-n-r.svg) | Lampade N/R: alimentazione normale presente |
| <img src="banco/levetta-d-automatico-normale.svg" width="90" alt=""> | [`levetta-d-automatico-normale.svg`](banco/levetta-d-automatico-normale.svg) | Levetta D verticale, controllo normale |
| <img src="banco/levetta-d-automatico-rovescio.svg" width="90" alt=""> | [`levetta-d-automatico-rovescio.svg`](banco/levetta-d-automatico-rovescio.svg) | Levetta D verticale, controllo rovescio |
| <img src="banco/levetta-d-confermato-normale.svg" width="90" alt=""> | [`levetta-d-confermato-normale.svg`](banco/levetta-d-confermato-normale.svg) | Levetta D a sinistra: comando individuale in posizione normale |
| <img src="banco/levetta-d-confermato-rovescio.svg" width="90" alt=""> | [`levetta-d-confermato-rovescio.svg`](banco/levetta-d-confermato-rovescio.svg) | Levetta D a destra: comando individuale in posizione rovescia |
| <img src="banco/levetta-d-senza-controllo.svg" width="90" alt=""> | [`levetta-d-senza-controllo.svg`](banco/levetta-d-senza-controllo.svg) | Levetta D verticale, mancanza di controllo in posizione normale: lampada lampeggiante |
| <img src="banco/levetta-tb-s-destra.svg" width="90" alt=""> | [`levetta-tb-s-destra.svg`](banco/levetta-tb-s-destra.svg) | Levetta Tb/S a destra: manovra automatica del segnale |
| <img src="banco/levetta-tb-s-sinistra.svg" width="90" alt=""> | [`levetta-tb-s-sinistra.svg`](banco/levetta-tb-s-sinistra.svg) | Levetta Tb/S a sinistra (Tb), spiombata: soccorso |
| <img src="banco/levetta-tb-s-verticale.svg" width="90" alt=""> | [`levetta-tb-s-verticale.svg`](banco/levetta-tb-s-verticale.svg) | Levetta Tb/S verticale: segnale mantenuto a via impedita |
| <img src="banco/levetta-tbd-attivabile.svg" width="90" alt=""> | [`levetta-tbd-attivabile.svg`](banco/levetta-tbd-attivabile.svg) | Levetta TbD (immobilizzazione deviatoi) attivabile dopo il Tacc: lampada bianca |
| <img src="banco/levetta-tbd-riposo.svg" width="90" alt=""> | [`levetta-tbd-riposo.svg`](banco/levetta-tbd-riposo.svg) | Levetta TbD (immobilizzazione deviatoi) a riposo, sigillata |
| <img src="banco/levetta-tcd-attivabile.svg" width="90" alt=""> | [`levetta-tcd-attivabile.svg`](banco/levetta-tcd-attivabile.svg) | Levetta TcD (controllo deviatoi) attivabile dopo il Tacc: lampada bianca |
| <img src="banco/levetta-tcd-riposo.svg" width="90" alt=""> | [`levetta-tcd-riposo.svg`](banco/levetta-tcd-riposo.svg) | Levetta TcD (controllo deviatoi) a riposo, sigillata |
| <img src="banco/levetta-tcpl-riposo.svg" width="90" alt=""> | [`levetta-tcpl-riposo.svg`](banco/levetta-tcpl-riposo.svg) | Levetta TcPL (controllo passaggio a livello) a riposo, sigillata |
| <img src="banco/levetta-tl-tm-destra.svg" width="90" alt=""> | [`levetta-tl-tm-destra.svg`](banco/levetta-tl-tm-destra.svg) | Levetta Tl/Tm a destra (Tm): bloccamento manuale, lampada rossa lampeggiante |
| <img src="banco/levetta-tl-tm-origine-bloccata.svg" width="90" alt=""> | [`levetta-tl-tm-origine-bloccata.svg`](banco/levetta-tl-tm-origine-bloccata.svg) | Levetta Tl/Tm verticale con lampada rossa fissa: punto origine bloccato |
| <img src="banco/levetta-tl-tm-riposo.svg" width="90" alt=""> | [`levetta-tl-tm-riposo.svg`](banco/levetta-tl-tm-riposo.svg) | Levetta Tl/Tm verticale: riposo |
| <img src="banco/levetta-tl-tm-sinistra.svg" width="90" alt=""> | [`levetta-tl-tm-sinistra.svg`](banco/levetta-tl-tm-sinistra.svg) | Levetta Tl/Tm a sinistra (Tl), spiombata: liberazione artificiale del punto origine |
| <img src="banco/levetta-tld-riposo.svg" width="90" alt=""> | [`levetta-tld-riposo.svg`](banco/levetta-tld-riposo.svg) | Levetta TlD a riposo, sigillata, lampada bianca accesa |
| <img src="banco/levetta-tz-attiva.svg" width="90" alt=""> | [`levetta-tz-attiva.svg`](banco/levetta-tz-attiva.svg) | Levetta Tz a sinistra, spiombata: segnale di avanzamento attivo |
| <img src="banco/levetta-tz-riposo.svg" width="90" alt=""> | [`levetta-tz-riposo.svg`](banco/levetta-tz-riposo.svg) | Levetta Tz a riposo, sigillata, lampada bianca accesa |
| <img src="banco/pulsante-itinerario-registrato.svg" width="90" alt=""> | [`pulsante-itinerario-registrato.svg`](banco/pulsante-itinerario-registrato.svg) | Pulsante di itinerario con comando registrato: lampada bianca |
| <img src="banco/pulsante-itinerario-riposo.svg" width="90" alt=""> | [`pulsante-itinerario-riposo.svg`](banco/pulsante-itinerario-riposo.svg) | Pulsante di itinerario a riposo |
| <img src="banco/pulsante-tacc.svg" width="90" alt=""> | [`pulsante-tacc.svg`](banco/pulsante-tacc.svg) | Pulsante Tacc, accensione controlli |
| <img src="banco/tabulatore-cdb.svg" width="90" alt=""> | [`tabulatore-cdb.svg`](banco/tabulatore-cdb.svg) | Tabulatore numerico dei circuiti di binario |

## Esempi

| Simbolo | File | Descrizione |
| :---: | --- | --- |
| <img src="esempi/stazione-esempio.svg" width="360" alt=""> | [`stazione-esempio.svg`](esempi/stazione-esempio.svg) | Quadro luminoso della stazione di esempio a due binari |

## Da disegnare

- Altri aspetti dei segnali a tre luci, segnali a candeliere e segnali bassi
- Vela quadra con segnale di avanzamento o di avvio, o con spie sullo stante
- Deviatoi inglesi, fermadeviatoi e scarpe fermacarri
- Levette `PL`, `Fd`, `Te`, `Tsm`, `Tbo`, `Tcl`, `Bj`, `Dis`, `TP`
- Tasti del blocco conta-assi e del blocco banalizzato
- Tastiera ACEIT
