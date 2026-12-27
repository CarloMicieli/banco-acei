# Istruzioni per l'uso del banco ACEI

Guida al banco di manovra e al quadro luminoso di un **Apparato Centrale Elettrico a pulsanti di Itinerario (ACEI)**: che cosa mostrano le luci, a che cosa servono pulsanti e levette, come si forma e si libera un itinerario, che cosa fare quando l'apparato si ferma.

> [!WARNING]
> **Documento didattico.** Serve a capire il funzionamento dell'ACEI e a usare il simulatore Rusty Rails. Non è una norma di esercizio e non va usato su impianti reali: lì valgono solo le istruzioni del gestore dell'infrastruttura e le Istruzioni di dettaglio dell'impianto. Le procedure di soccorso provengono in parte da un'edizione del 1959 e da guide non ufficiali.

I numeri tra parentesi quadre rimandano ai [Riferimenti](#12-riferimenti).

## Indice

1. [In breve](#1-in-breve)
2. [Concetti fondamentali](#2-concetti-fondamentali)
3. [Il quadro luminoso](#3-il-quadro-luminoso)
4. [Il banco di manovra](#4-il-banco-di-manovra)
5. [La stazione di esempio](#5-la-stazione-di-esempio)
6. [Formare un itinerario](#6-formare-un-itinerario)
7. [Passaggio del treno e liberazione](#7-passaggio-del-treno-e-liberazione)
8. [Esercizi guidati](#8-esercizi-guidati)
9. [Anormalità e soccorsi](#9-anormalità-e-soccorsi)
10. [Manovre, blocco e telecomando](#10-manovre-blocco-e-telecomando)
11. [Glossario](#11-glossario)
12. [Riferimenti](#12-riferimenti)

## 1. In breve

Per ricevere o far partire un treno, in condizioni normali:

1. **Controlla** che gli scudetti di origine e di fine siano accesi a luce bianca fissa.
2. **Premi** il pulsante dell'itinerario (per esempio `1-II`) e tienilo premuto finché si accende la sua lampada.
3. **Attendi**: l'apparato manovra i deviatoi, verifica le condizioni, blocca il percorso e apre il segnale.
4. **Verifica** sul quadro che il segnale sia a via libera.
5. **Non fare altro**: il treno, passando, richiude il segnale e libera l'itinerario.

Per annullare un comando, **estrai** il pulsante. Se una fase non si completa, l'ultima indicazione comparsa dice dove cercare la causa: vedi il [capitolo 9](#9-anormalità-e-soccorsi).

## 2. Concetti fondamentali

### 2.1 Che cos'è un ACEI

Un apparato centrale riunisce in un solo posto la manovra a distanza degli enti di una stazione (deviatoi, segnali, passaggi a livello), il controllo dei circuiti di binario e i **collegamenti di sicurezza**: vincoli per cui un segnale può aprirsi solo se tutti gli enti interessati sono nella posizione voluta, e questi non possono più muoversi finché il vincolo dura [[2]](#rif-2) [[4]](#rif-4).

Nell'ACEI un solo pulsante comanda l'intero itinerario. I vincoli non sono meccanici, come nei vecchi apparati a leve, ma realizzati da relè: si parla di *serratura elettrica* [[1]](#rif-1).

Il primo ACEI italiano entrò in servizio a Pontelagoscuro nel 1955 [[6]](#rif-6). Oggi la tecnologia è progressivamente sostituita dagli apparati computerizzati (ACC e ACCM); i sistemi di supervisione della rete continuano a ricevere dagli ACEI la posizione dei treni [[7]](#rif-7).

### 2.2 Le parti dell'apparato

| Parte | Funzione |
| --- | --- |
| **Banco di manovra (BM)** | Pulsanti e levette con cui si danno i comandi |
| **Quadro luminoso (QL)** | Schema della stazione con lo stato di ogni ente |
| **Sala relè** | Logica di sicurezza; non è accessibile a chi opera al banco |
| **Alimentazione** | Centralina, rete normale e riserva |
| **Enti di piazzale** | Segnali, casse di manovra, circuiti di binario, passaggi a livello |

### 2.3 I cinque principi

| Principio | Significato pratico |
| --- | --- |
| **Comando a itinerari** | Un pulsante dispone tutti gli enti del percorso |
| **Leve libere** | Nulla impedisce fisicamente di premere un pulsante: un comando incompatibile semplicemente non ha effetto |
| **Comando perduto** | Un comando non eseguibile non resta in memoria: va ripetuto quando le condizioni ci sono |
| **Distruzione automatica** | Il treno annulla il comando che ha utilizzato |
| **Liberazione elastica** | Ogni tratto torna disponibile appena il treno lo abbandona, senza attendere la fine dell'itinerario |

Gli ACEI semplificati per linee a semplice binario (I 0/18, I 0/19, I 0/20) hanno invece la **liberazione rigida**: tutto si libera insieme, alla fine [[6]](#rif-6).

### 2.4 Itinerari, punti e pulsanti

- Un **itinerario** è il percorso predisposto per un treno; un **istradamento** è quello per una manovra.
- Ogni itinerario va da un **punto origine** a un **punto finale**, indicati sul quadro da *scudetti*.
- I punti **di linea** hanno numeri arabi (1, 2), quelli **di stazione** numeri romani (I, II).

| Sigla | Lettura | Tipo |
| --- | --- | --- |
| `1-II` | dal punto 1 al binario II | arrivo |
| `II-2` | dal binario II al punto 2 | partenza |
| `1-II` seguito da `II-2` | attraversamento senza fermata | transito |

### 2.5 Circuiti di binario

Il **circuito di binario (c.d.b.)** è un tratto isolato in cui le rotaie fanno da conduttori: gli assi di un veicolo lo mettono in corto e l'apparato rileva l'occupazione. Una stessa condizione di "occupato" può quindi indicare un treno **oppure un guasto**. Secondo la funzione, un c.d.b. può essere [[2]](#rif-2):

- **di immobilizzazione**: se occupato, impedisce la manovra del deviatoio;
- **di occupazione**: se occupato, dispone il segnale a via impedita. Quello di *occupazione permanente* distrugge anche il comando;
- **di liberazione**: se libero, permette di sciogliere i bloccamenti;
- **di stazionamento**: indica se il binario è libero.

### 2.6 Condizioni di un itinerario

L'apparato non controlla solo i binari percorsi dal treno, ma anche:

- i **deviatoi laterali**, che garantiscono l'*indipendenza* da altri movimenti;
- la **zona di uscita**, cioè il tratto oltre la fine dell'arrivo: 50 m se l'itinerario termina a un segnale di partenza distinto per binario, 100 m negli altri casi [[2]](#rif-2);
- i passaggi a livello e, per le partenze, lo stato della linea.

Per ogni impianto queste condizioni sono riassunte nella **tabella delle condizioni**.

## 3. Il quadro luminoso

Il quadro riproduce i binari con una simbologia propria. La regola generale è semplice:

| Luce | Significato generale |
| --- | --- |
| **Spenta** | Ente a riposo |
| **Bianca** | Bloccato per un itinerario, o condizione presente |
| **Rossa** | Occupato, oppure punto origine bloccato |
| **Lampeggiante** | Operazione in corso o controllo mancante |

I simboli seguenti sono disegni originali del progetto. L'aspetto reale cambia secondo epoca e costruttore; il catalogo completo è in [symbols/README.md](../symbols/README.md).

### 3.1 Circuiti di binario

| Simbolo | Stato | Significato |
| :---: | --- | --- |
| <img src="../symbols/quadro/cdb-libero.svg" width="100" alt="Circuito di binario libero: striscia spenta"> | Spento | Libero, nessun itinerario |
| <img src="../symbols/quadro/cdb-bloccato.svg" width="100" alt="Circuito di binario bloccato da un itinerario: striscia bianca"> | Bianco | Libero e bloccato da un itinerario |
| <img src="../symbols/quadro/cdb-occupato.svg" width="100" alt="Circuito di binario occupato o guasto: striscia rossa"> | Rosso | Occupato o guasto |

### 3.2 Deviatoi

Si illumina il ramo verso cui il deviatoio è disposto. L'indicazione compare quando il deviatoio è bloccato o il suo c.d.b. è occupato [[1]](#rif-1).

| Simbolo | Stato | Significato |
| :---: | --- | --- |
| <img src="../symbols/quadro/deviatoio-riposo.svg" width="100" alt="Deviatoio non interessato da itinerari: strisce spente"> | Spento | Non bloccato e non occupato |
| <img src="../symbols/quadro/deviatoio-normale.svg" width="100" alt="Deviatoio bloccato con controllo in posizione normale"> | Bianco sul ramo normale | Bloccato, controllo in posizione normale (N) |
| <img src="../symbols/quadro/deviatoio-rovescio.svg" width="100" alt="Deviatoio bloccato con controllo in posizione rovescia"> | Bianco sul ramo deviato | Bloccato, controllo in posizione rovescia (R) |
| <img src="../symbols/quadro/deviatoio-occupato.svg" width="100" alt="Deviatoio in posizione normale con circuito di binario occupato"> | Rosso | C.d.b. del deviatoio occupato |
| <img src="../symbols/quadro/deviatoio-senza-controllo.svg" width="100" alt="Deviatoio bloccato senza controllo: tratto lampeggiante bianco"> | Lampeggiante | In manovra, oppure **manca il controllo** |

**Controllo** significa due cose insieme: posizione corretta e fermascambiatura efficiente [[2]](#rif-2).

L'**intallonabilità a comando** è un vincolo aggiuntivo, attivato per i deviatoi incontrati di punta che ne sono dotati:

| Simbolo | Stato | Significato |
| :---: | --- | --- |
| <img src="../symbols/quadro/intallonabilita-non-attiva.svg" width="100" alt="Deviatoio intallonabile a comando: intallonabilità non in atto"> | Spento | Non in atto |
| <img src="../symbols/quadro/intallonabilita-attiva.svg" width="100" alt="Deviatoio intallonabile a comando: intallonabilità in atto"> | Bianco fisso | In atto |
| <img src="../symbols/quadro/intallonabilita-anormale.svg" width="100" alt="Deviatoio intallonabile a comando: anormalità, luce lampeggiante"> | Bianco lampeggiante | Anormalità del dispositivo |

### 3.3 Scudetti

Sono l'indicazione più importante: dicono a che punto è l'itinerario.

| Simbolo | Aspetto | Punto origine | Punto finale |
| :---: | --- | --- | --- |
| <img src="../symbols/quadro/scudetto-bianco.svg" width="100" alt="Scudetto di punto di linea: luce bianca fissa"> | Bianco fisso | A riposo | A riposo |
| <img src="../symbols/quadro/scudetto-bianco-lampeggiante.svg" width="100" alt="Scudetto di punto di linea: luce bianca lampeggiante"> | Bianco lampeggiante | Comando registrato, verifiche in corso | Comando registrato |
| <img src="../symbols/quadro/scudetto-spento.svg" width="100" alt="Scudetto di punto di linea: spento"> | Spento | Anormalità, o punto in uso come finale | Punto finale bloccato |
| <img src="../symbols/quadro/scudetto-rosso.svg" width="100" alt="Scudetto di punto di linea: luce rossa fissa"> | Rosso fisso | **Punto origine bloccato** | – |
| <img src="../symbols/quadro/scudetto-rosso-lampeggiante.svg" width="100" alt="Scudetto di punto di linea: luce rossa lampeggiante"> | Rosso lampeggiante | Bloccamento manuale con `Tm` | – |

Negli impianti più vecchi il bloccamento del punto origine era segnalato da una **freccia rossa** separata, con lo scudetto spento [[3]](#rif-3).

### 3.4 Segnali

Il quadro ripete le luci effettive del segnale. Nei simboli del progetto lo stante è dalla parte da cui arriva il treno e la luce più lontana dallo stante è la più alta. Il quadro illustrato da Segnali Ferroviari Italiani indica le luci dall'alto con I, II e III [[4]](#rif-4).

**Aspetti principali** di un segnale di 1ª categoria con avviso accoppiato [[8]](#rif-8):

| Simbolo | Aspetto | Il segnale | Il segnale successivo |
| :---: | --- | --- | --- |
| <img src="../symbols/quadro/segnale-2-luci-rosso.svg" width="100" alt="Segnale a due luci disposto a via impedita"> | Rosso | **Via impedita** | – |
| <img src="../symbols/quadro/segnale-2-luci-verde.svg" width="100" alt="Segnale a due luci: verde"> | Verde | Via libera | A via libera, corretto tracciato |
| <img src="../symbols/quadro/segnale-2-luci-giallo.svg" width="100" alt="Segnale a due luci: giallo"> | Giallo | Via libera | A via impedita |
| <img src="../symbols/quadro/segnale-2-luci-giallo-lampeggiante.svg" width="100" alt="Segnale a due luci: giallo lampeggiante"> | Giallo lampeggiante | Via libera | A via libera, ma a distanza ridotta da un altro segnale chiuso o disposto per una deviata |
| <img src="../symbols/quadro/segnale-2-luci-giallo-verde.svg" width="100" alt="Segnale a due luci: giallo e verde fissi"> | Giallo e verde fissi | Via libera | A via libera, da impegnare a 30 km/h |
| <img src="../symbols/quadro/segnale-2-luci-giallo-verde-lampeggianti.svg" width="100" alt="Segnale a due luci: giallo e verde lampeggianti insieme"> | Giallo e verde lampeggianti insieme | Via libera | A via libera, da impegnare a 60 km/h (100 km/h se lampeggiano alternati) |
| <img src="../symbols/quadro/segnale-2-luci-rosso-verde.svg" width="100" alt="Segnale a due luci: rosso e verde"> | Rosso sopra verde | Via libera con **conferma di riduzione** a 30, 60 o 100 km/h | A via libera, corretto tracciato |
| <img src="../symbols/quadro/segnale-2-luci-rosso-giallo.svg" width="100" alt="Segnale a due luci: rosso e giallo"> | Rosso sopra giallo | Come sopra | A via impedita |
| <img src="../symbols/quadro/segnale-3-luci-rosso-giallo-giallo.svg" width="100" alt="Segnale a tre luci: rosso e due gialli"> | Rosso sopra due gialli | Via libera con conferma di riduzione a 30 km/h | Arresto a distanza molto ridotta, su binario corto o parzialmente ingombro |

La luce rossa sopra un'altra luce **non** significa quindi via impedita. La velocità da rispettare è quella annunciata dall'avviso precedente.

**Vela tonda e vela quadra.** Un segnale posto **a destra** del binario ha la vela quadrata; a sinistra, o sull'asse del binario, è rotonda [[8]](#rif-8). Il significato delle luci non cambia. Sul quadro le luci sono disegnate quadrate; la forma del simbolo è ricavata da due quadri disegnati, non da una fotografia.

<img src="../symbols/quadro/segnale-vela-quadra-2-luci-rosso.svg" width="100" alt="Segnale a vela quadra (a destra del binario), due luci: rosso">

**Segnali di soccorso e spie**

| Simbolo | Aspetto | Significato |
| :---: | --- | --- |
| <img src="../symbols/quadro/segnale-spento.svg" width="100" alt="Segnale spento: manca il controllo"> | Spento | Manca il controllo del segnale: allarme |
| <img src="../symbols/quadro/segnale-avanzamento-attivo.svg" width="100" alt="Segnale di protezione a via impedita con segnale di avanzamento attivo"> | Due luci bianche fisse | Segnale di **avanzamento** attivo |
| <img src="../symbols/quadro/segnale-avanzamento-lampeggiante.svg" width="100" alt="Segnale di protezione a via impedita con segnale di avanzamento a luci lampeggianti"> | Due luci bianche lampeggianti | Avanzamento, con verifica dell'itinerario da parte del macchinista |
| <img src="../symbols/quadro/segnale-avvio-attivo.svg" width="100" alt="Segnale di partenza a via impedita con segnale di avvio a luci blu fisse"> | Due luci blu fisse | Segnale di **avvio** attivo |
| <img src="../symbols/quadro/segnale-avvio-lampeggiante.svg" width="100" alt="Segnale di partenza a via impedita con segnale di avvio a luci blu lampeggianti"> | Due luci blu lampeggianti | Avvio, con verifica dell'itinerario da parte del macchinista |
| <img src="../symbols/quadro/segnale-partenza-condizioni.svg" width="100" alt="Segnale di partenza a via libera con spia delle condizioni accesa"> | Spia bianca sullo stante | Partenza: esistono le condizioni per l'apertura |
| <img src="../symbols/quadro/segnale-partenza-tb.svg" width="100" alt="Segnale di partenza a via impedita con spia lampeggiante per azionamento del Tb"> | Spia lampeggiante | Partenza: è stato azionato il `Tb` |

Colori e lampeggio di avanzamento e avvio sono quelli proiettati **verso il treno** [[8]](#rif-8). La ripetizione sul quadro può essere diversa: per l'avanzamento è bianca fissa in [[1]](#rif-1) e [[2]](#rif-2), lampeggiante nell'edizione 1959 [[3]](#rif-3); quella dell'avvio non è descritta nelle fonti lette e il simbolo è una proposta del progetto. Il significato dei due segnali è nel [paragrafo 4.6](#46-segnali-di-avanzamento-e-di-avvio).

### 3.5 Blocco, annuncio treni e passaggi a livello

| Simbolo | Significato |
| :---: | --- |
| <img src="../symbols/quadro/blocco-libero.svg" width="100" alt="Sezione di blocco libera, senso orientato verso destra"> | Sezione di blocco libera; la freccia accesa indica il senso stabilito |
| <img src="../symbols/quadro/blocco-occupato.svg" width="100" alt="Sezione di blocco occupata o guasta, senso orientato verso destra"> | Sezione di blocco occupata o guasta |
| <img src="../symbols/quadro/annuncio-treno-acceso.svg" width="100" alt="Annuncio treno: treno in avvicinamento"> | Annuncio treno (A.T.): un treno si avvicina; suona anche una suoneria |
| <img src="../symbols/quadro/pl-aperto.svg" width="100" alt="Passaggio a livello con controllo di barriere aperte"> | Passaggio a livello con controllo di barriere aperte |
| <img src="../symbols/quadro/pl-chiuso.svg" width="100" alt="Passaggio a livello con controllo di barriere chiuse"> | Passaggio a livello con controllo di barriere chiuse |
| <img src="../symbols/quadro/pl-senza-controllo.svg" width="100" alt="Passaggio a livello senza controllo di chiusura: luce lampeggiante"> | Manca la concordanza tra comando e posizione delle barriere |

## 4. Il banco di manovra

I pulsanti di itinerario occupano il centro del banco. Ai lati si trovano le levette dei punti origine, dei segnali e dei deviatoi, e i tasti di soccorso. La composizione varia con l'impianto.

> **Convenzione dei disegni.** La freccia sulla levetta indica dove è ruotata. Il pallino pieno in basso a sinistra è il **piombo** (oggi un sigillo di alluminio); tratteggiato, significa rimosso.

### 4.1 Pulsanti di itinerario

Sono disposti a tavola pitagorica: all'incrocio tra il punto di linea e il binario c'è l'itinerario che li collega.

| Pulsante | Stato |
| :---: | --- |
| <img src="../symbols/banco/pulsante-itinerario-riposo.svg" width="80" alt="Pulsante di itinerario a riposo"> | Lampada spenta: a riposo, oppure comando non registrato o già distrutto |
| <img src="../symbols/banco/pulsante-itinerario-registrato.svg" width="80" alt="Pulsante di itinerario con comando registrato: lampada bianca"> | Lampada bianca: **comando registrato** |

| Azione | Effetto |
| --- | --- |
| **Premere** | Comanda l'itinerario |
| **Rilasciare** | Il pulsante torna al centro; il comando registrato resta |
| **Estrarre** | Distrugge il comando e richiude il segnale |

La lampada accesa dice che il comando è registrato, **non** che il segnale è aperto.

### 4.2 Levetta Tl/Tm: punto origine

Ce n'è una per ogni punto origine.

| Levetta | Posizione | Effetto |
| :---: | --- | --- |
| <img src="../symbols/banco/levetta-tl-tm-riposo.svg" width="80" alt="Levetta Tl/Tm verticale: riposo"> | Verticale | Riposo |
| <img src="../symbols/banco/levetta-tl-tm-origine-bloccata.svg" width="80" alt="Levetta Tl/Tm verticale con lampada rossa fissa: punto origine bloccato"> | Verticale, lampada rossa fissa | Punto origine bloccato dall'itinerario |
| <img src="../symbols/banco/levetta-tl-tm-destra.svg" width="80" alt="Levetta Tl/Tm a destra (Tm): bloccamento manuale, lampada rossa lampeggiante"> | **Destra: `Tm`** | Bloccamento manuale del percorso, secondo la posizione attuale dei deviatoi; lampada rossa lampeggiante |
| <img src="../symbols/banco/levetta-tl-tm-sinistra.svg" width="80" alt="Levetta Tl/Tm a sinistra (Tl), spiombata: liberazione artificiale del punto origine"> | **Sinistra: `Tl`**, piombata | Liberazione artificiale del punto origine |

`Tm` e `Tl` sono opposti: uno blocca, l'altro libera.

### 4.3 Levetta Tb/S: segnale

Ce n'è una per ogni segnale. La posizione ordinaria è **a destra**, non verticale.

| Levetta | Posizione | Effetto |
| :---: | --- | --- |
| <img src="../symbols/banco/levetta-tb-s-destra.svg" width="80" alt="Levetta Tb/S a destra: manovra automatica del segnale"> | **Destra** | Manovra automatica: il segnale si apre quando l'itinerario è pronto |
| <img src="../symbols/banco/levetta-tb-s-verticale.svg" width="80" alt="Levetta Tb/S verticale: segnale mantenuto a via impedita"> | Verticale | Segnale chiuso, o trattenuto a via impedita |
| <img src="../symbols/banco/levetta-tb-s-sinistra.svg" width="80" alt="Levetta Tb/S a sinistra (Tb), spiombata: soccorso"> | **Sinistra: `Tb`**, piombata | Soccorso: supera alcune condizioni mancanti, ma non dà la via libera |

### 4.4 Levetta D: deviatoio

| Levetta | Posizione | Effetto |
| :---: | --- | --- |
| <img src="../symbols/banco/levetta-d-automatico-normale.svg" width="80" alt="Levetta D verticale, controllo normale"> | Verticale | Automatico: lo comandano gli itinerari. Lampada bianca = controllo normale |
| <img src="../symbols/banco/levetta-d-automatico-rovescio.svg" width="80" alt="Levetta D verticale, controllo rovescio"> | Verticale | Automatico. Lampada blu = controllo rovescio |
| <img src="../symbols/banco/levetta-d-confermato-normale.svg" width="80" alt="Levetta D a sinistra: comando individuale in posizione normale"> | Sinistra | Comando individuale in normale |
| <img src="../symbols/banco/levetta-d-confermato-rovescio.svg" width="80" alt="Levetta D a destra: comando individuale in posizione rovescia"> | Destra | Comando individuale in rovescio |
| <img src="../symbols/banco/levetta-d-senza-controllo.svg" width="80" alt="Levetta D verticale, mancanza di controllo in posizione normale: lampada lampeggiante"> | Lampada lampeggiante | In manovra, oppure manca il controllo |

- Una levetta lasciata a sinistra o a destra **impedisce la registrazione** degli itinerari che richiedono la posizione opposta. Dopo l'uso va riportata verticale.
- In molti banchi le lampade si accendono solo dopo aver azionato `Tacc`.
- La levetta non muove un deviatoio bloccato, occupato, senza controllo iniziale o non alimentato.

Levette simili comandano i passaggi a livello (`PL`: sinistra chiude, destra apre) e i fermadeviatoi (`Fd`).

### 4.5 Tasti di soccorso

Si usano solo in caso di anormalità. Sono piombati perché escludono un controllo dell'apparato: l'accertamento passa alla persona che li aziona.

| Tasto | Funzione | Che cosa esclude |
| :---: | --- | --- |
| <img src="../symbols/banco/levetta-tbd-riposo.svg" width="80" alt="Levetta TbD (immobilizzazione deviatoi) a riposo, sigillata"><br>`TbD` | Manovra di un deviatoio con c.d.b. di immobilizzazione occupato | La libertà del c.d.b. |
| <img src="../symbols/banco/levetta-tcd-riposo.svg" width="80" alt="Levetta TcD (controllo deviatoi) a riposo, sigillata"><br>`TcD` | Manovra di un deviatoio senza controllo della posizione iniziale | Il controllo iniziale |
| <img src="../symbols/banco/levetta-tcpl-riposo.svg" width="80" alt="Levetta TcPL (controllo passaggio a livello) a riposo, sigillata"><br>`TcPL` | Soccorso per la mancanza di controllo di un passaggio a livello | Il controllo delle barriere |
| <img src="../symbols/banco/levetta-tld-riposo.svg" width="80" alt="Levetta TlD a riposo, sigillata, lampada bianca accesa"><br>`TlD` | Liberazione artificiale di un c.d.b. del percorso, con il tabulatore | L'occupazione di quel c.d.b. |
| <img src="../symbols/banco/levetta-tz-riposo.svg" width="80" alt="Levetta Tz a riposo, sigillata, lampada bianca accesa"><br>`Tz` | Attiva il segnale di avanzamento o di avvio | **Tutte le condizioni di sicurezza** |

Il **tabulatore** serve a comporre il numero del c.d.b. da liberare. Nei banchi più vecchi c'era un tasto `Tlb` per ogni circuito.

<img src="../symbols/banco/tabulatore-cdb.svg" width="164" alt="Tabulatore numerico dei circuiti di binario">

**`Tb` e `Tz` non sono equivalenti.** Con `Tb` l'itinerario resta formato e bloccato, e il segnale di soccorso si spegne al passaggio del treno. Con `Tz` non c'è alcuna garanzia e il segnale resta acceso finché la levetta non torna normale.

### 4.6 Segnali di avanzamento e di avvio

Autorizzano il treno a superare un segnale chiuso o spento [[8]](#rif-8). Nei testi più vecchi l'avanzamento si chiama *segnale di chiamata*.

| | Avanzamento | Avvio |
| --- | --- | --- |
| **Luci verso il treno** | Due bianche, orizzontali | Due blu, orizzontali |
| **Dove** | Segnali di protezione e di partenza interni | Segnali di partenza, anche esterni; protezione di bivi e posti di comunicazione |
| **Blocco** | – | Richiede la **via libera di blocco** |
| **Fino a dove** | Al segnale successivo, dove il treno si ferma **anche se è a via libera** | Verso la linea |

In entrambi i casi il treno riparte dopo la fermata, con **marcia a vista** e a non più di **30 km/h** sull'itinerario, che potrebbe non essere libero.

| Luci | Livello di degrado | Che cosa deve fare il macchinista |
| --- | --- | --- |
| **Fisse** | 1° | Procedere come sopra |
| **Lampeggianti** | 2° | Ricevere gli ordini sull'itinerario, **fermarsi prima di ogni deviatoio** e verificarne la disposizione |

> [!NOTE]
> La distinzione ricorda quella tra `Tb` (itinerario controllato dall'apparato) e `Tz` (nessun controllo). È però una deduzione: nessuna delle fonti lette associa espressamente le luci fisse al `Tb` e le lampeggianti al `Tz`.

### 4.7 Altri comandi e lampade

| Sigla | Funzione |
| --- | --- |
| `Tacc` | Accende le lampade di controllo e abilita, per un tempo limitato, `TbD` e `TcD` |
| `TtD`, `TtS`, `TtAlim`, `TtAT` | Tacitano le suonerie di deviatoi, segnali, alimentazione e annuncio treni |
| `N` / `R` | Alimentazione normale / di riserva |
| `Te` | Ripristina i controlli dei deviatoi persi per mancanza dell'energia a 48 V |
| `Tsm` | Sopprime manualmente la codifica dei c.d.b. |
| `Tbo` | Ricevimento su binario parzialmente ingombro, con aspetto rosso-giallo-giallo. In alcune località si accende anche una **I** luminosa [[8]](#rif-8) |
| `Tcl` | Esclude le condizioni dei deviatoi laterali |
| `Bj` | Protegge un binario interrotto impedendo le partenze verso di esso |
| `RD` | Riscaldamento dei deviatoi |
| `Dis`, `TP` | Disabilitazione dell'impianto e tracciato permanente |
| `TlBca`, `TmRCs` | Liberazione artificiale e richiesta di consenso del blocco conta-assi |
| Amperometro | Mostra l'assorbimento dei motori durante la manovra |

Tacitare una suoneria non risolve l'anormalità. Finché è tacitata, un secondo guasto dello stesso gruppo può essere segnalato solo dalle lampade [[3]](#rif-3).

## 5. La stazione di esempio

Gli esempi usano una stazione di fantasia su linea a semplice binario, con due binari e blocco conta-assi. I deviatoi si supporranno privi di intallonabilità a comando e i c.d.b. non codificati.

![Quadro della stazione di esempio](../symbols/esempi/stazione-esempio.svg)

- **A** e **B**: segnali di protezione. **C**, **D**: partenze verso levante. **E**, **F**: partenze verso ponente.
- **D1** e **D2**: in posizione normale portano al binario I, in rovescia al binario II.
- I c.d.b. **1** e **4** fanno da occupazione permanente per i segnali A e B; **2** e **3** per i segnali di partenza verso ponente e verso levante.

**Pulsanti sul banco**

| | Arrivo da 1 | Arrivo da 2 | Partenza per 1 | Partenza per 2 |
| --- | :---: | :---: | :---: | :---: |
| **Binario II** | `1-II` | `2-II` | `II-1` | `II-2` |
| **Binario I** | `1-I` | `2-I` | `I-1` | `I-2` |

**Tabella delle condizioni** (semplificata, elaborata per questo esempio)

| Itinerario | Segnale | Deviatoi | C.d.b. del percorso | Zona di uscita | Altre condizioni |
| --- | :---: | --- | --- | :---: | --- |
| `1-I` | A | D1 N | 1, 2, I | 3 | C a via impedita |
| `1-II` | A | D1 R | 1, 2, II | 3 | D a via impedita |
| `2-I` | B | D2 N | 4, 3, I | 2 | E a via impedita |
| `2-II` | B | D2 R | 4, 3, II | 2 | F a via impedita |
| `I-1` | E | D1 N | 2, 1 | – | Blocco verso 1 |
| `II-1` | F | D1 R | 2, 1 | – | Blocco verso 1 |
| `I-2` | C | D2 N | 3, 4 | – | Blocco verso 2 |
| `II-2` | D | D2 R | 3, 4 | – | Blocco verso 2 |

In questo esempio sono ammesse insieme solo queste coppie: l'arrivo e la partenza che formano un transito (`1-I` con `I-2`, `1-II` con `II-2`, `2-I` con `I-1`, `2-II` con `II-1`) e le partenze opposte da binari diversi (`I-1` con `II-2`, `II-1` con `I-2`). Due arrivi contemporanei non sono ammessi, perché ciascuno impegna la zona di uscita dell'altro.

## 6. Formare un itinerario

### 6.1 Prima di comandare

- Scudetti di origine e di fine **bianchi fissi**.
- Nessuna striscia bianca o rossa sul percorso.
- Levette `D` interessate **verticali**.
- Levetta `Tb/S` del segnale **a destra**.
- Per una partenza: blocco libero e orientato nel senso giusto.

### 6.2 Le fasi

```mermaid
flowchart TD
    A[1. Comando] --> B[2. Registrazione]
    B --> C[3. Verifica della libertà della via]
    C --> D[4. Bloccamento del percorso]
    D --> E[5. Verifica degli enti]
    E --> F[6. Bloccamento del punto origine]
    F --> G[7. Condizioni di linea, intallonabilità, codifica]
    G --> H[8. Segnale a via libera]
```

Le fonti dividono la sequenza in modo leggermente diverso; l'ordine è lo stesso. In genere dura meno di una decina di secondi [[1]](#rif-1).

| Fase | Che cosa fa l'apparato | Che cosa vedi |
| --- | --- | --- |
| **1. Comando** | Invia ai deviatoi la richiesta di posizione | Le lampade dei deviatoi in manovra lampeggiano; l'amperometro si muove |
| **2. Registrazione** | Controlla che non ci siano itinerari incompatibili o levette contrarie | **Si accende la lampada del pulsante**; i due scudetti lampeggiano bianchi |
| **3. Libertà della via** | Controlla c.d.b. del percorso, laterali e di uscita, e i segnali che devono essere a via impedita | Nessuna nuova indicazione |
| **4. Bloccamento del percorso** | Vincola deviatoi e passaggi a livello | **Striscia bianca**; lo scudetto finale si spegne; i deviatoi ancora in moto lampeggiano |
| **5. Verifica degli enti** | Attende il controllo di tutti i deviatoi e PL | Le strisce dei deviatoi diventano fisse |
| **6. Bloccamento del punto origine** | Rende stabile il bloccamento | **Scudetto di origine rosso fisso**; lampada `Tl/Tm` rossa fissa |
| **7. Condizioni finali** | Verifica la linea (solo partenze); attiva intallonabilità e codifica, se previste | Si accendono le spie relative |
| **8. Segnale** | Sceglie l'aspetto e apre | **Il segnale mostra la via libera** |

### 6.3 Esempio: arrivo 1-II

Situazione: D1 è in posizione normale; un treno si avvicina da ponente.

1. Suona l'annuncio treno. Tacitalo.
2. Premi `1-II`. D1 inizia la manovra verso rovescio.
3. Si accende la lampada del pulsante: rilascialo. Gli scudetti `1` e `II` lampeggiano.
4. L'apparato trova liberi 1, 2, II e 3, e il segnale D a via impedita. La striscia 1-2-II diventa bianca e lo scudetto `II` si spegne.
5. D1 raggiunge il controllo: lampada blu fissa.
6. Lo scudetto `1` diventa rosso fisso, come la lampada `Tl/Tm 1`.
7. Il segnale A si apre al **rosso sopra giallo**: riduzione di velocità, perché il percorso è in deviata, e avviso di via impedita, perché D è chiuso.

### 6.4 Particolarità delle partenze

Il segnale di partenza si apre solo se sono presenti anche le condizioni di linea [[5]](#rif-5):

- sezione di blocco libera, o consenso ottenuto;
- consensi dei passaggi a livello di linea e assenza di allarmi;
- controllo degli eventuali deviatoi in linea;
- consenso del dirigente centrale operativo, sulle linee telecomandate.

### 6.5 Annullare un comando

Estrai il pulsante. L'effetto dipende dalla fase raggiunta:

| Situazione | Effetto |
| --- | --- |
| Prima del bloccamento del punto origine | Il percorso si scioglie |
| Punto origine bloccato, treno ancora lontano (*bloccamento di approccio*) | Il segnale si chiude e l'itinerario si libera da solo |
| Punto origine bloccato, treno in approccio, oppure *bloccamento permanente* | Il segnale si chiude ma l'itinerario **resta bloccato**: serve `Tl`, dopo gli accertamenti |

Il vincolo dell'ultimo caso evita di muovere i deviatoi davanti a un treno che potrebbe non riuscire a fermarsi.

## 7. Passaggio del treno e liberazione

La liberazione è automatica. Esempio con `1-II`:

| Il treno... | L'apparato... | Che cosa vedi |
| --- | --- | --- |
| occupa **1** | Chiude il segnale A e distrugge il comando | A rosso; lampada `1-II` spenta; 1 rosso |
| occupa **2** | Mantiene bloccato D1 | 2 rosso |
| libera **1** | Libera il punto origine | Scudetto `1` bianco; lampada `Tl/Tm 1` spenta; 1 spento |
| libera **2**, contenuto in **II** | Libera D1 e il punto finale | 2 spento; scudetto `II` bianco; II resta rosso |

Per una **partenza** il punto finale si libera quando il treno ha abbandonato tutti i c.d.b. dell'itinerario e, dove prevista, è cessata la codifica. Con il blocco elettrico manuale occorre anche riportare normale la maniglia di richiesta `Mr` [[5]](#rif-5).

**Occupazione permanente**: se il primo c.d.b. torna libero, il segnale non si riapre. Per un secondo treno bisogna comandare un nuovo itinerario.

## 8. Esercizi guidati

### 8.1 Incrocio di due treni

Il treno P arriva da ponente, il treno L da levante.

1. Comanda `1-I`. P entra e si ferma sul binario I.
2. Attendi che P sia tutto nel binario: 1 e 2 spenti, scudetti `1` e `I` bianchi.
3. Comanda `2-II`. D2 va in rovescio; L entra sul binario II.
4. Attendi che L abbia liberato 4 e 3 e che la sezione verso levante sia libera.
5. Orienta il blocco verso levante, se necessario, e comanda `I-2`: D2 torna normale e P parte.
6. Quando la sezione verso ponente è libera, comanda `II-1`: D1 va in rovescio e L parte.

**Da osservare:** al punto 3, se 2 fosse ancora occupato dalla coda di P, l'itinerario non si formerebbe, perché 2 è zona di uscita di `2-II`.

### 8.2 Transito sul binario I

1. Comanda `1-I` e attendi l'apertura di A.
2. Comanda `I-2`: si apre C, e A passa all'aspetto corrispondente.

L'arrivo va comandato per primo. In quest'ordine la verifica che C sia a via impedita, richiesta da `1-I`, è già stata superata.

### 8.3 Comando perduto

1. Comanda `1-I`.
2. Senza annullarlo, premi `1-II`: la lampada non si accende.
3. Fai passare il treno e libera l'itinerario. `1-II` **non** parte da solo: va premuto di nuovo.

### 8.4 Levetta dimenticata

1. Porta `D1` a sinistra (normale).
2. Premi `1-II`: il comando non si registra, perché serve D1 rovescio.
3. Riporta `D1` verticale e ripeti.

## 9. Anormalità e soccorsi

### 9.1 Metodo

1. **Leggi** l'ultima indicazione ottenuta: la causa è nella fase successiva.
2. **Accerta** sul posto, o con mezzi equivalenti, ciò che l'apparato non garantisce.
3. **Usa il soccorso più limitato** che risolve il problema. `Tz` è l'ultimo.
4. **Riporta** la levetta in posizione normale appena possibile.
5. **Annota** sul modulo **M.125a** causa, tasto, piombo rimosso, data e ora; **avvisa** la manutenzione.

### 9.2 Dove si è fermato l'itinerario?

| Che cosa vedi | Fase non riuscita | Cause da cercare | Rimedio |
| --- | --- | --- | --- |
| Lampada del pulsante **spenta**, scudetti bianchi fissi | Registrazione | Itinerario incompatibile; levetta `D` contraria; punto non a riposo; comando guasto | Eliminare la causa e ripetere |
| Lampada accesa, scudetti **lampeggianti**, nessuna striscia | Libertà della via | C.d.b. occupato o guasto; segnale finale senza controllo di via impedita | Se è un guasto accertato: `Tb` |
| **Striscia bianca**, scudetto di origine ancora lampeggiante | Verifica degli enti | Deviatoio o PL senza controllo | [9.3](#93-deviatoio-senza-controllo) o `TcPL` |
| Scudetto e lampada **rossi fissi**, segnale chiuso | Condizioni finali o manovra del segnale | `Tb/S` verticale; intallonabilità; codifica; linea non libera; segnale guasto | `Tb/S` a destra; poi `Tb` per i guasti ammessi |

**Quando `Tb` non basta:**

- c.d.b. di **occupazione permanente** occupato o guasto;
- **deviatoio** senza controllo.

Se in questi casi l'anormalità non si risolve, resta il movimento a via impedita, con `Tz` ([9.6](#96-uso-di-tz)) o con prescrizione al treno.

La mancanza della via libera di blocco non si supera con `Tb`: si applicano le norme sul distanziamento dei treni.

### 9.3 Deviatoio senza controllo

Distingui prima di tutto **quando** è mancato il controllo.

**A. Il controllo non arriva dopo una manovra elettrica**

1. Distruggi il comando estraendo il pulsante.
2. Prova alcune manovre di saggio con la levetta `D`. **Non serve `TcD`.** Per alcuni tipi di deviatoio la prova è vietata [[2]](#rif-2).
3. Se il controllo torna in entrambe le posizioni, riporta `D` verticale e ripeti l'itinerario.
4. Se manca ancora, fai visitare il deviatoio.

**B. Il controllo è caduto senza che il deviatoio fosse comandato**

Il deviatoio potrebbe essere stato **tallonato**, cioè forzato da un veicolo.

1. **Prima** di ogni manovra, fai verificare sul posto aghi, contraghi e tiranti.
2. Se è danneggiato, escludilo dalla circolazione. Se è intallonabile ed è stato tallonato, è fuori servizio.
3. Se è integro:
   - riporta verticali tutte le levette `D`;
   - aziona `Tacc`: la lampada di `TcD` si accende;
   - spiomba e ruota `TcD` a sinistra;
   - manovra `D` nella posizione voluta.
4. Dopo un tallonamento il controllo deve tornare in **entrambe** le posizioni. Se il tallonamento è escluso, basta quello della posizione da utilizzare.

**C. Il deviatoio non si muove perché il suo c.d.b. è occupato**

1. Accerta che il circuito sia guasto, oppure che i veicoli siano **fermi e del tutto fuori** dal deviatoio.
2. Aziona `Tacc`, poi `TbD`, poi manovra `D`.

Se il motore non è alimentato, controlla l'interruttore a scatto; in ultima istanza si ricorre alla manovra a mano, con l'interruttore aperto e sigillato.

### 9.4 Circuito di binario guasto

1. Fai visitare il binario: veicoli, corpi estranei a contatto con le rotaie, **rotaie rotte**.
2. Con una rotaia rotta il binario si interrompe: nessun tasto di soccorso.
3. Se il binario è integro e libero, considera guasto il circuito.
4. Con il comando registrato, spiomba `Tb/S` e portala a sinistra. L'itinerario si blocca e si attiva il segnale di avanzamento (arrivi) o di avvio (partenze), dove esiste.
5. Dopo che il treno ha superato il segnale, riporta la levetta a destra.

Un guasto che mostra **libero** un circuito occupato è molto più raro e più pericoloso. Se il segnale non si chiude al passaggio del treno, porta subito `Tb/S` in verticale.

### 9.5 L'itinerario non si libera

**Punto origine ancora rosso dopo il passaggio del treno**

1. Accerta che il treno abbia lasciato il primo c.d.b. e che il segnale sia a via impedita. Se il treno non è passato, accerta che sia fermo prima del segnale o che possa rispettarlo.
2. Se la lampada del pulsante è ancora accesa, estrai il pulsante.
3. Se è rimasta la codifica, può servire prima `Tsm`.
4. Spiomba e ruota `Tl/Tm` a sinistra (`Tl`), mantenendola fino alla liberazione.

**Un tratto resta rosso e quelli successivi restano bianchi**

L'apparato si comporta come se il treno si fosse spezzato.

1. Accerta che il treno sia **completo** e che abbia lasciato tutto l'itinerario.
2. Accerta che nella zona non ci siano altri movimenti.
3. Componi sul tabulatore il numero del c.d.b. guasto.
4. Spiomba e ruota `TlD` a sinistra, poi rilascia.
5. Con più circuiti guasti, ripeti uno alla volta nel **senso di marcia** del treno.

Le strisce bianche scompaiono; il circuito guasto **resta rosso**. Se era l'ultimo, controlla lo scudetto finale, che deve tornare bianco.

### 9.6 Uso di Tz

`Tz` esclude ogni controllo: la sicurezza dipende da chi opera. Prima di azionarlo [[2]](#rif-2) [[3]](#rif-3):

1. Verifica ogni deviatoio e PL secondo la tabella delle condizioni; assicura quelli senza controllo.
2. Conferma i deviatoi con le levette `D`.
3. Blocca il percorso con `Tm` e **mantieni** la levetta fino all'arresto o alla liberazione.
4. Verifica che la via sia libera.
5. Sospendi tutti i movimenti non indipendenti.
6. Spiomba e aziona `Tz`, per **un solo treno**. Suona una suoneria non tacitabile.
7. Riporta `Tz` normale appena il treno ha superato il segnale.

Per una partenza va accertata anche la via libera di blocco, richiesta dal segnale di avvio.

### 9.7 Scheda rapida dei soccorsi

| Problema | Soccorso | Accertamento essenziale |
| --- | --- | --- |
| C.d.b. del percorso guasto | `Tb` | Binario libero e integro |
| C.d.b. di occupazione permanente guasto | `Tm` + `Tz` | Tutti quelli di 9.6 |
| Deviatoio immobilizzato da c.d.b. | `Tacc` + `TbD` + `D` | Veicoli fermi e fuori dal deviatoio |
| Controllo del deviatoio caduto | `Tacc` + `TcD` + `D` | Visita sul posto |
| PL senza controllo di chiusura | `TcPL` | Barriere chiuse, o attraversamento protetto |
| Segnale spento o incerto | `Tb/S` verticale | Tenerlo a via impedita; se non è possibile, segnale d'arresto a mano o prescrizioni al treno [[8]](#rif-8) |
| Punto origine non liberato | `Tl` | Treno passato, o fermo prima del segnale |
| Percorso non liberato | Tabulatore + `TlD` | Treno completo e fuori dall'itinerario |

## 10. Manovre, blocco e telecomando

### 10.1 Istradamenti di manovra

Dove ci sono i **segnali bassi**, gli istradamenti si comandano come gli itinerari, con tre differenze [[1]](#rif-1) [[3]](#rif-3):

- il bloccamento avviene **senza verificare che la via sia libera**, perché una manovra può raggiungere veicoli fermi;
- il segnale basso si chiude quando l'**ultimo** asse libera il c.d.b. a monte, così resta visibile anche a una locomotiva che spinge. Le due luci bianche sono orizzontali per la fermata e verticali per il libero passaggio [[8]](#rif-8);
- la liberazione artificiale usa il tasto `Tlap`.

### 10.2 Blocco

| Sistema | Che cosa cambia al banco |
| --- | --- |
| **Conta-assi (Bca)** | La sezione è libera quando gli assi usciti sono pari a quelli entrati. `TmRCs` prenota il senso, `TlBca` libera artificialmente |
| **Automatico a correnti fisse (BAcf)** | Occupazione rilevata dai c.d.b. di linea |
| **Automatico a correnti codificate (BAcc)** | Come sopra, con ripetizione dei segnali in macchina: gli itinerari di corretto tracciato sono codificati |
| **Banalizzato** | I due binari si percorrono in entrambi i sensi: servono i tasti di inversione e di fuori servizio (`Cs/Rc`, `Rc/Cs`, `Tb/BA`, `Tb/fs`) |
| **Elettrico manuale (BEM)** | Consenso scambiato tra le stazioni con gli strumenti di blocco |

### 10.3 Impianto disabilitato e telecomando

- Con `Dis` la stazione è disabilitata e i deviatoi restano sul corretto tracciato.
- Con `TP` si attiva il **tracciato permanente**: gli itinerari di corsa si comandano da soli all'avvicinarsi dei treni e i segnali mostrano la **P luminosa**: fissa se tutto è regolare, lampeggiante se il treno deve verificare i deviatoi [[8]](#rif-8).
- Con il telecomando i comandi arrivano dal posto centrale e svolgono la funzione dei pulsanti.

### 10.4 Varianti di ACEI

| Tipo | Caratteristica |
| --- | --- |
| I 0/14 (1955) | Primo schema |
| I 0/15, I 0/16 (1971) | Schemi successivi; I 0/16 per blocco a correnti codificate |
| I 0/17, **ACEIT** | Comando con tastiera (tabulatore) al posto dei pulsanti |
| I 0/18, I 0/19, I 0/20 | Semplificati, a liberazione rigida; `Tl/S` riunisce `Tl/Tm` e `Tb/S` |
| V350, V401 e altri | Varianti per telecomando, comando e controllo centralizzato |

## 11. Glossario

| Termine | Significato |
| --- | --- |
| **ACC / ACCM** | Apparato centrale computerizzato / multistazione |
| **Avanzamento / avvio** | Segnali di soccorso per superare un segnale chiuso |
| **Bloccamento** | Vincolo che immobilizza gli enti di un itinerario |
| **C.d.b.** | Circuito di binario |
| **Controllo** | Conferma elettrica della posizione e della fermascambiatura |
| **Corretto tracciato** | Percorso senza deviate |
| **DCO** | Dirigente centrale operativo |
| **DM** | Dirigente movimento, oggi regolatore della circolazione |
| **Distruzione** | Annullamento di un comando |
| **Di punta / di calcio** | Deviatoio percorso dagli aghi verso il cuore / dal cuore verso gli aghi |
| **Ente** | Apparecchio di piazzale controllato dall'apparato |
| **Fermascambio** | Dispositivo che assicura gli aghi in posizione |
| **Normale / rovescio** | Le due posizioni di un deviatoio |
| **Occupazione** | Ritorno del segnale a via impedita per effetto del treno |
| **Spiombare** | Rimuovere il piombo o il sigillo di un tasto di soccorso |
| **Tacitare** | Interrompere una suoneria |
| **Tallonare** | Forzare di calcio un deviatoio disposto per l'altro ramo |
| **Via libera / via impedita** | Segnale che autorizza / vieta il passaggio |

## 12. Riferimenti

Consultati il 27 dicembre 2026.

### Fonti citate

1. <a id="rif-1"></a>F. Canepa, L. Mazzucco, S. Giusto, [*Apparati centrali elettrici a pulsanti di itinerario (A.C.E.I.)*](https://www.mastodontedeigiovi.com/upload/gestione-plastico/istruzioni_ACEI.pdf), versione 2.0. Base dei capitoli su banco, quadro e blocco.
2. <a id="rif-2"></a>A. Trespidi, [*A.C.E.I.*](https://centrostudi-stasa.com/wp-content/uploads/2022/12/ACEI-ibook.pdf), Centro Studi STASA. Fasi, anormalità e deviatoi.
3. <a id="rif-3"></a>Ministero dei Trasporti – Ferrovie dello Stato, *Istruzioni per l'esercizio degli apparati centrali*, libro III, sezione 5ª, edizione 1959, ristampa 1961. Copia digitalizzata. Procedure ufficiali **storiche**; esiste un'edizione successiva del 1971 (IS 22.5), non consultata.
4. <a id="rif-4"></a>A. Martino, [*Apparati Centrali Elettrici a pulsanti di Itinerario (ACEI)*](https://www.segnalifs.it/sfi/it/ac/N_acei.htm), [Segnali Ferroviari Italiani](https://www.segnalifs.it/). Letto da copia salvata.
5. <a id="rif-5"></a>A. Martino, [*Funzionamento degli apparati ACEI*](https://www.segnalifs.it/sfi/it/ac/N_aceiesempio.htm), Segnali Ferroviari Italiani. Letto da copia salvata.
6. <a id="rif-6"></a>Wikipedia, [*Apparato centrale elettrico a itinerari*](https://it.wikipedia.org/wiki/Apparato_centrale_elettrico_a_itinerari). Storia, schemi e costruttori.
7. <a id="rif-7"></a>RFI, [*Sistemi di supervisione e regolazione*](https://www.rfi.it/it/Sicurezza-e-tecnologie/tecnologie/ccs/Sistemi-di-supervisione-e-regolazione.html).
8. <a id="rif-8"></a>A. Martino, *La segnaletica ferroviaria italiana* nella infrastruttura ferroviaria nazionale gestita da RFI, edizione personalizzata aggiornata al 10 dicembre 2026, PDF distribuito da [Segnali Ferroviari Italiani](https://www.segnalifs.it/). Rielaborazione privata dei testi normativi RFI: punti 2.1.4, 2.5.4, 2.8, 2.10.1, 3.2 e 16.1.

### Altre fonti consultate

- Ferrovie dello Stato, *Specifiche tecniche generali per impianti A.C.E.I.*, ottobre 1995: requisiti di banco e quadro (consultate in parte).
- [ACEI-PC](https://www.treni2000.it/acei-pc/) di P. Burdizzo e relative [specifiche](https://www.treni2000.it/acei-pc/specifiche.htm): elenco di simboli e comandi di un emulatore.
- [ACEI v.2](https://www.acei.rossochioso.com/): simulatore, non più supportato dal 1° marzo 2023.
- [Simulatore ACEI](https://simulatoreacei.altervista.org/): simulazione dei circuiti a relè.

### Da consultare

- Ferrovie.it, [articolo 82](https://www.ferrovie.it/portale/articoli/82): indicato come fonte, ma **non letto** perché il sito blocca l'accesso automatico. Nessuna informazione di questo documento proviene da lì.
