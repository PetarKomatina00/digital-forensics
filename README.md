# Digital Forensics

Digital Forensics je lokalna veb aplikacija za pregled Ethernet mrežnih snimaka. Učitaj `.pcap` ili `.pcapng`, izdvoji saobraćaj po IP adresi ili portu, pregledaj zaglavlja i izvezi rezultat u PDF.

## Zašto postoji

PCAP snimak može da sadrži mnogo pojedinačnih frejmova, a pri analizi često nas zanima samo jedna veza ili grupa paketa. Aplikacija omogućava da od originalnog snimka dođeš do konkretnog nalaza koji možeš da ponoviš i podeliš. Na primer, možeš da izdvojiš TCP pakete poslate na port 80 i priložiš PDF sa njihovim adresama, dužinama i TCP zaglavljima.

## Šta aplikacija prikazuje

| Funkcija | Šta dobijaš |
| --- | --- |
| **Import capture** | Izbor Ethernet snimka u formatu `.pcap` ili `.pcapng`, do 16 MiB. Dobijaš poruku ako ekstenzija nije dozvoljena ili ako sadržaj ne može da se pročita. Ako novi import ne uspe, prethodno učitani snimak ostaje dostupan. |
| **Sažetak** | Broj prikazanih paketa, zbir njihovih dužina, broj jedinstvenih IPv4 adresa i broj paketa u kojima je pronađen parametar `appid`. Sažetak prati primenjene filtere. |
| **Packet explorer** | Izvor i odredište, protokol, dužina i oznaka nalaza. Proširivanjem reda možeš da vidiš Ethernet, IPv4 i TCP zaglavlja kada su dostupna. Tekstualni TCP sadržaj možeš da otvoriš u detaljima reda. |
| **Packet filters** | Tačno podudaranje po izvornoj ili odredišnoj IP adresi i TCP portu. Svi popunjeni kriterijumi primenjuju se zajedno. **Reset** vraća kompletan uvezeni snimak. |
| **Traffic analysis** | Grafikon dužine svakog paketa u bajtovima, prema redosledu u prikazanom izboru. Dugme **View traffic analysis** otvara grafikon trenutne selekcije. |
| **Export PDF** | Sažetak i tabele za trenutni izbor, sa adresama, dužinama, Ethernet podacima, TCP sekvencom, ACK brojem i zastavicama. Izveštaj označava prisustvo App ID-ja. |

## Kako se pokreće

Potreban je Docker sa Compose dodatkom. Iz korena repozitorijuma pokreni:

```bash
docker compose up --build
```

Otvori `http://localhost:8080`. Ako je port zauzet, na Linuxu ili macOS-u možeš da pokreneš `APP_PORT=8081 docker compose up --build` i otvoriš port 8081. Vrednost `APP_PORT=8081` možeš da postaviš i u lokalnom `.env` fajlu pored `compose.yaml`. Za zaustavljanje pokreni `docker compose down`.

Docker slike instaliraju potrebne zavisnosti iz lock fajlova i uključuju libpcap i fontove za PDF. Pri prvom buildu Dockeru je potreban pristup registrima slika i zavisnosti.

## Primer analize

1. Klikni **Import capture** i izaberi svoj Ethernet snimak.
2. U polje **Destination port** upiši `80` i klikni **Apply filters**. Po potrebi dodaj i **Source IP** da izdvojiš tačno određenu adresu.
3. Proširi jedan red i uporedi dužinu paketa, TCP zastavice i sekvencu. Oznaka **App ID present** znači da je parser pronašao parametar `appid` u tekstualnoj liniji HTTP zahteva.
4. Otvori **View traffic analysis** da uporediš dužine paketa u tom izboru.
5. Sa prikaza paketa klikni **Export PDF** dok je filter aktivan. Ako si se u međuvremenu vratio sa grafikona, ponovo primeni filter pre izvoza.
6. Zabeleži kriterijume u beleškama uz PDF. Izveštaj sadrži odabrane pakete, ali ne beleži vrednosti polja filtera.

## Kako pronaći App ID u snimku

1. Klikni **Import capture** i u dijalogu odaberi `.pcapng` ili `.pcap` fajl.
2. U tabeli **Captured packets** pogledaj kolonu **Finding**. Oznaka **App ID present** znači da je parser pronašao parametar `appid` u liniji HTTP zahteva.
3. Klikni **+** uz označeni red i otvori **View raw TCP payload**. U sintetičkom primeru ispod, parametar u zahtevu je `appid=demo`.

| Import snimka | Oznaka u tabeli |
| --- | --- |
| ![Dugme Import capture pre izbora snimka](docs/screenshots/01-import-pcapng.png) | ![Kolona Finding prikazuje oznaku App ID present](docs/screenshots/02-app-id-in-table.png) |

![Detalji paketa sa sintetičkim parametrom appid=demo](docs/screenshots/03-app-id-in-http-request.png)

Za snimke ekrana korišćeni su sintetički paketi. [PDF vodič za aplikaciju](docs/Digital-Forensics-vodic.pdf)

## Kako radi iznutra

1. **React i TypeScript** upravljaju izborom fajla, stanjem uvezenog snimka, tabelom i filterima. **Recharts** prikazuje dužine paketa.
2. **Nginx** isporučuje frontend i prosleđuje zahteve ispod `/api/` Rust servisu preko interne Docker mreže. Na računaru je izložen samo frontend port na lokalnoj adresi.
3. **Axum** proverava ekstenziju i ograničenje veličine. Backend privremeno zapisuje sadržaj u fajl, a **libpcap** čita snimak. Rust parser izdvaja dostupna Ethernet, IPv4 i TCP zaglavlja. Privremeni fajl se uklanja po završetku obrade.
4. Frontend dobija strukturisane pakete kao JSON i zadržava ih u memoriji kartice dok je aplikacija otvorena. Filteri nad uvezenim snimkom izvršavaju se u pregledaču. Osvežavanje stranice zahteva novi import.
5. Pri izvozu frontend šalje izabrane pakete Rust servisu. **genpdf** kreira PDF sa sažetkom, numerisanim stranicama i ponovljenim zaglavljima tabela. Sirovi TCP sadržaj i konkretne vrednosti App ID-ja se izostavljaju iz dokumenta. IP i MAC adrese ostaju vidljive.

### API kroz Docker

| Ruta | Namena |
| --- | --- |
| `GET /api/health` | Provera da backend odgovara. |
| `POST /api/import?filename=capture.pcapng` | Prima sirove bajtove fajla i vraća JSON niz paketa. API vraća 415 za nepodržanu ekstenziju, 422 za nečitljiv snimak ili nepodržani tip veze i 413 za preveliki zahtev. |
| `POST /api/export` | Prima JSON niz odabranih paketa i vraća PDF. Telo zahteva ograničeno je na 32 MiB. |
| `GET /api/` i `GET /api/filter` | Rute za opcioni snimak `get_endpoint.pcapng` u radnom direktorijumu backenda. Interaktivni import koristi sopstveno stanje u pregledaču. |

## Opseg analize

Aplikacija podržava Ethernet snimke i detaljno obrađuje dostupna IPv4 i TCP zaglavlja. Kod drugih protokola prikazuju se podaci koje parser može da izdvoji. TCP portovi nisu dostupni za pakete bez TCP zaglavlja. Nalaz `appid` odnosi se na čitljivu liniju HTTP zahteva unutar pojedinačnog TCP paketa. Aplikacija ne rekonstruiše TCP tokove niti dešifruje TLS. Grafikon prikazuje redosled i dužine paketa, pa se iz njega ne može zaključiti brzina protoka kroz vreme.

## Provera instalacije

- `docker compose ps` prikazuje da su oba servisa podignuta, a backend označen kao zdrav.
- `curl -fsS http://localhost:8080/api/health` vraća `ok`.
- U pregledaču učitaj poznati snimak, primeni filter i proveri da preuzeti PDF sadrži očekivani broj paketa.
