# Corpus inventory, 22 December 2026 (TASK-001)

Source: GeM Intelligence database, read-only session (`default_transaction_read_only = on`). Bid data was last refreshed on 30 November 2026. Nothing was written to the database or to B2.

Counting rules:

- 47 test rows are left out.
- Reverse-auction rows (`/R/`) repeat a parent bid, so they are counted once in table 1.1 and left out after that.
- "With PDF" means the main bid PDF is stored, found by its `showbidDocument` link. The `PRIMARY` role alone misses some of them. Value and ATC outcome can only be read for these bids.
- "ATC file" means a document typed `ATC`. Some bids have an ATC file but no main PDF.

## 1. Bids

### 1.1 Totals

| Measure | Count |
| --- | --- |
| All rows in the bids table | 165,190 |
| Test rows (left out) | 47 |
| Bids | 148,194 |
| Reverse-auction rows | 16,949 |
| Bids with PDF | 24,227 |
| Bids whose attachments were scanned | 19,775 |
| Last refresh | 2026-11-30 |

<details><summary>Query</summary>

```sql
select count(*) as all_rows,
  count(*) filter (where not coalesce(b.raw_data ? 'b_type', false)) as test_rows,
  count(*) filter (where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/B/%') as bids,
  count(*) filter (where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/R/%') as reverse_auction_rows,
  count(*) filter (where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/B/%' and exists (select 1 from bid_documents d where d.bid_id = b.id and d.source_url like '%/showbidDocument/%')) as bids_with_pdf,
  count(*) filter (where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/B/%' and b.attachments_scanned_at is not null) as bids_attachments_scanned,
  max(b.last_seen_at)::date as last_refresh
from bids b;
```

</details>

### 1.2 Bids by year

| Year | Bids | With PDF |
| --- | --- | --- |
| 2025 | 26 | 7 |
| 2026 | 148,168 | 24,220 |

<details><summary>Query</summary>

```sql
select extract(year from b.bid_start_date)::int as year, count(*) as bids, count(d.bid_id) as with_pdf
from bids b left join (select distinct bid_id from bid_documents where source_url like '%/showbidDocument/%') d on d.bid_id = b.id
where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/B/%' group by 1 order by 1;
```

</details>

### 1.3 Bids by month (bid start date)

| Month | Bids | With PDF |
| --- | --- | --- |
| 2025-01 | 1 | 1 |
| 2025-02 | 2 | 1 |
| 2025-04 | 1 | 1 |
| 2025-08 | 3 | 0 |
| 2025-09 | 1 | 0 |
| 2025-10 | 4 | 2 |
| 2025-11 | 2 | 0 |
| 2025-12 | 12 | 2 |
| 2026-01 | 10 | 5 |
| 2026-02 | 11 | 3 |
| 2026-03 | 14 | 6 |
| 2026-04 | 36 | 7 |
| 2026-05 | 71 | 19 |
| 2026-06 | 117 | 18 |
| 2026-07 | 1201 | 234 |
| 2026-08 | 17,327 | 3833 |
| 2026-09 | 10,660 | 517 |
| 2026-10 | 61,460 | 9311 |
| 2026-11 | 57,261 | 10,267 |

<details><summary>Query</summary>

```sql
select to_char(b.bid_start_date, 'YYYY-MM') as month, count(*) as bids, count(d.bid_id) as with_pdf
from bids b left join (select distinct bid_id from bid_documents where source_url like '%/showbidDocument/%') d on d.bid_id = b.id
where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/B/%' group by 1 order by 1;
```

</details>

### 1.4 Goods and services

From GeM's own `b_type` field. GeM does not record "mixed", so goods bids with installation or services cannot be counted yet.

| Type | Structure | Bids | With PDF |
| --- | --- | --- | --- |
| Goods | CUSTOM | 41,874 | 6380 |
| Goods | STANDARD | 39,105 | 6430 |
| Goods | BOQ | 29,420 | 5108 |
| Goods | RATE_CONTRACT | 22 | 1 |
| Services | STANDARD | 29,924 | 5197 |
| Services | CUSTOM | 7849 | 1111 |

<details><summary>Query</summary>

```sql
select case b.raw_data->'b_type'->>0 when '0' then 'Goods' when '1' then 'Services' end as type,
  b.procurement_structure as structure, count(*) as bids, count(d.bid_id) as with_pdf
from bids b left join (select distinct bid_id from bid_documents where source_url like '%/showbidDocument/%') d on d.bid_id = b.id
where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/B/%' group by 1, 2 order by 1, 3 desc;
```

</details>

### 1.5 Check: the stored `bid_type` column is wrong

Do not use `bids.bid_type`. It marks most goods bids as SERVICE.

| Stored bid_type | GeM type | Bids |
| --- | --- | --- |
| SERVICE | Goods | 96,494 |
| SERVICE | Services | 37,192 |
| PRODUCT | Goods | 11,969 |
| UNKNOWN_1 | Goods | 1958 |
| UNKNOWN_1 | Services | 581 |

<details><summary>Query</summary>

```sql
select b.bid_type as stored_bid_type, case b.raw_data->'b_type'->>0 when '0' then 'Goods' when '1' then 'Services' end as gem_type, count(*) as bids
from bids b where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/B/%' group by 1, 2 order by 3 desc;
```

</details>

### 1.6 Top 100 GeM categories

The name is the most common first part of the bid title. The three catch-all codes are not real categories.

| Rank | Code | Name | Type | Bids | With PDF | With ATC file |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | home_univ_univ_univ_univ | Custom item (catch-all) | Goods | 41,505 | 6322 | 3717 |
| 2 | home_boq_boql_boql_boq | BoQ (catch-all) | Goods | 29,200 | 5081 | 2188 |
| 3 | services_home_cust | Custom service (catch-all) | Services | 7962 | 1168 | 740 |
| 4 | services_home_manp_manp | Manpower Outsourcing Services | Services | 3293 | 543 | 296 |
| 5 | services_home_repa_re22373363 | Repair, Maintenance, and Installation of Plant/ Systems/Equipments (Ve | Services | 2689 | 492 | 283 |
| 6 | services_home_ve54336454_mont | Monthly Basis Cab & Taxi Hiring Services | Services | 2431 | 402 | 202 |
| 7 | services_home_gene | Repair and Overhauling Service | Services | 2384 | 488 | 215 |
| 8 | services_home_fa85086605_fa43870134 | Facility Management Services | Services | 2315 | 573 | 408 |
| 9 | services_home_cu15054518 | Customized AMC/CMC for Pre-owned Products | Services | 1294 | 184 | 111 |
| 10 | home_offi_offi_prin_tone | Toner Cartridges / Ink Cartridges / Consumables for Printers,Toner Car | Goods | 842 | 98 | 21 |
| 11 | home_info_comp_comp_entr | Entry and Mid Level Desktop Computer | Goods | 781 | 136 | 63 |
| 12 | services_home_manp_se16760331 | Security Manpower Service (Version 2.0) | Services | 712 | 102 | 56 |
| 13 | services_home_good_go73155712 | Goods Transport Services | Services | 607 | 89 | 81 |
| 14 | services_home_good_ha10251015 | Handling and Transport on Lumpsum Basis | Services | 602 | 110 | 86 |
| 15 | services_home_manp_ma44130178 | Manpower Outsourcing Services | Services | 602 | 116 | 58 |
| 16 | services_home_good_hand | Handling ,Transport and Other Mining Services | Services | 569 | 84 | 53 |
| 17 | services_home_logi_wa50317270 | Warehousing Service | Services | 567 | 59 | 167 |
| 18 | home_el05420327_ligh_exte_le13704051 | LED Luminaire For Road And Street Lights Conforming To IS 10322 (Part  | Goods | 554 | 119 | 62 |
| 19 | services_home_ev80610203_even | Event or Seminar or Workshop or Exhibition or Expo Management Service | Services | 454 | 88 | 68 |
| 20 | home_info_comp_comp_mida | High End Desktop Computer | Goods | 442 | 70 | 39 |
| 21 | home_info_comp_comp_al55870105 | All in One PC (V2) | Goods | 440 | 76 | 37 |
| 22 | services_home_pr22455282_hi85156607 | Hiring of Consultants | Services | 440 | 57 | 78 |
| 23 | home_dist_heat_cool_sp78454375 | Split Air Conditioner, Wall Mount Type (V3) ISI Marked to IS 1391 (Par | Goods | 438 | 67 | 32 |
| 24 | services_home_itse_hi12433188 | Hiring of Agency for IT Projects- Milestone basis | Services | 420 | 51 | 82 |
| 25 | services_home_prin_pape | Paper-based Printing Services | Services | 376 | 66 | 47 |
| 26 | home_info_comp_comp_en14305462 | Entry and Mid Level Laptop | Goods | 371 | 71 | 25 |
| 27 | services_home_hous_clea | Cleaning, Sanitation and Disinfection Service | Services | 338 | 51 | 31 |
| 28 | home_powe_elec_elec_xl32325872 | XLPE Cable for Working Voltage up to and Including 1.1 KV Marked To IS | Goods | 336 | 44 | 9 |
| 29 | services_home_test_cali | Calibration Services | Services | 308 | 52 | 37 |
| 30 | home_powe_batt_batt_st87064165 | Stationary Valve Regulated Lead Acid Batteries (V3) Conforming To IS 1 | Goods | 306 | 51 | 29 |
| 31 | services_home_ve54336454_mo21675431 | Monthly Basis Cab and Taxi Hiring Service | Services | 298 | 56 | 43 |
| 32 | home_info_comp_comp_hi86310775 | High End Laptop | Goods | 292 | 51 | 28 |
| 33 | home_lawe_secu_lock_safe | Safes (V3) ISI Marked to IS 550 | Goods | 288 | 48 | 22 |
| 34 | services_home_pr44838740 | Professional Painting Service | Services | 286 | 64 | 30 |
| 35 | home_clea_jani_wast_wa34510526 | Waste Container (V3) | Goods | 280 | 49 | 25 |
| 36 | home_info_comp_co36451542_in13781702 | Interactive Panels with CPU | Goods | 260 | 42 | 35 |
| 37 | home_ve66014551_moto_spec_tr17117346 | Tractors (V3) | Goods | 260 | 36 | 21 |
| 38 | services_home_an53158604_an00015311 | Annual Maintenance Service | Services | 248 | 42 | 31 |
| 39 | home_ve66014551_nonm_peda_tr76155726 | Tricycle or Rickshaw for Carrying Goods (V2) | Goods | 238 | 33 | 22 |
| 40 | home_pape_pape_prin_plai | Plain Copier Paper (V3) ISI Marked to IS 14490 | Goods | 231 | 47 | 13 |
| 41 | home_offi_offi_dupl_a3si | A3 Size Multifunction Printer (MFP) | Goods | 226 | 41 | 11 |
| 42 | home_powe_batt_powe_di33105125 | Diesel Power Generator (V2) | Goods | 226 | 39 | 29 |
| 43 | home_labo_labo_la63211864_re78812521 | Reverse Osmosis based Water Treatment System above 50 LPH Capacity (V2 | Goods | 221 | 41 | 24 |
| 44 | home_clea_wate_wate_po45484267 | Potable Water Purification System DE | Goods | 216 | 45 | 12 |
| 45 | home_el34134111_elec_powe_onli | Online UPS (?10 KVA) With Battery Conforming To IS 16242 (Part 1) | Goods | 216 | 34 | 14 |
| 46 | home_offi_offi_dupl_a4an | A4 and Legal Size Multifunction Printer (MFP) | Goods | 216 | 35 | 12 |
| 47 | home_el05420327_ligh_port_oc40878326 | Octagonal Pole (V2) | Goods | 209 | 48 | 20 |
| 48 | home_ve66014551_moto_pass_ec71260103 | E-cart for Goods | Goods | 204 | 31 | 15 |
| 49 | services_home_manp_se05510230 | DGR Empanelled ESM Security Services | Services | 204 | 23 | 22 |
| 50 | services_home_good_go26725013 | Goods Transport Service – Per Trip based  Service | Services | 197 | 40 | 20 |
| 51 | services_home_fa85086605_fa85714406 | Facility Management Service- Manpower based (Version 2) | Services | 192 | 38 | 31 |
| 52 | home_info_comp_comp_fi74635204 | Fixed Computer Workstation (V2) | Goods | 168 | 23 | 24 |
| 53 | home_info_comp_comp_se77371828 | Servers (V2) | Goods | 166 | 24 | 22 |
| 54 | services_home_an66847024 | ANNUAL MAINTENANCE SERVICES FOR WATER PURIFICATION AND CONDITIONING SY | Services | 165 | 27 | 15 |
| 55 | home_fu14684684_acco_fu82806882_re71201828 | Revolving Chair (V5) | Goods | 164 | 33 | 11 |
| 56 | services_home_rest_ca18172618 | Catering service (Event Based) | Services | 164 | 33 | 24 |
| 57 | services_home_manp_ma41218221 | Manpower Outsourcing Services | Services | 159 | 34 | 23 |
| 58 | services_home_good_go61253067 | Goods Transport Service – Per KM Based Service | Services | 158 | 36 | 12 |
| 59 | home_el63626345_ligh_exte_hi10587672 | High Mast Lighting Tower for large area with LED Flood Lighting System | Goods | 154 | 52 | 17 |
| 60 | services_home_op43301481_op57235581 | Operation And Maintenance Of Other Machines And Plants | Services | 152 | 25 | 15 |
| 61 | home_el63626345_ligh_exte_hi62104106 | High Mast Lighting Octagonal Tower for Small area with LED Flood Light | Goods | 151 | 47 | 11 |
| 62 | services_home_de54274143 | Design Installation and Maintenance of Educational Lab/Centre | Services | 149 | 23 | 16 |
| 63 | home_dome_cons_audi_te62485268 | Television (V3) | Goods | 147 | 17 | 6 |
| 64 | services_home_cafe_ca77481370 | Canteen Service | Services | 147 | 23 | 13 |
| 65 | home_el05420327_ligh_inte_whit | 12 Watt White-LED Based Solar Street Lighting System As Per MNRE Speci | Goods | 146 | 42 | 30 |
| 66 | home_publ_sign_sign_si88236380 | Signage Board (V4) | Goods | 143 | 25 | 14 |
| 67 | home_dist_heat_cool_dr07113352 | Drinking Water Coolers (V4) ISI Marked To IS 1475 | Goods | 141 | 19 | 15 |
| 68 | services_home_amco | AMC of Integrated Security and Surveillance System | Services | 140 | 26 | 12 |
| 69 | home_ve66014551_moto_spec_fabr | Fabricated Special Purpose Vehicle on Truck/Van | Goods | 136 | 24 | 11 |
| 70 | home_ve66014551_moto_spec_hopp | Hopper Tipper Dumper for Garbage | Goods | 136 | 21 | 8 |
| 71 | home_info_comp_co66467174_comp | Computer Printer (V2) | Goods | 131 | 20 | 7 |
| 72 | home_ve66014551_moto_spec_tank | Tanker on Agricultural Trailer | Goods | 126 | 27 | 14 |
| 73 | home_lawe_secu_surv_ca82087436 | Camera for CCTV System (V3) | Goods | 123 | 23 | 16 |
| 74 | services_home_ve54336454_shor | Short Term Cab & Taxi Hiring Services | Services | 123 | 17 | 8 |
| 75 | services_home_rest_ca71416537 | Catering service (Duration Based) | Services | 121 | 25 | 15 |
| 76 | services_home_op43301481_op61731466 | Operation and Maintenance Of Electrical Systems/Electrical Installatio | Services | 120 | 25 | 14 |
| 77 | services_home_ve54336454_ve03875333 | Vehicle Hiring Service | Services | 120 | 16 | 7 |
| 78 | home_el05420327_ligh_exte_deco | Decorative Lightning Pole (V2) | Goods | 119 | 19 | 14 |
| 79 | services_home_heal_loca | Local Chemist Empanelment Service | Services | 119 | 14 | 11 |
| 80 | services_home_tr64181578_prof | Professional Training Services (Version 2) | Services | 117 | 23 | 11 |
| 81 | services_home_an53158604_amcf | Annual Maintenance Service  | Services | 114 | 14 | 6 |
| 82 | services_home_hous_hiri | Hiring of Sanitation Service | Services | 114 | 20 | 16 |
| 83 | home_el05420327_ligh_exte_le66054140 | LED Luminaire For Floodlight Conforming To IS 10322 (Part 5/Section 5) | Goods | 112 | 28 | 13 |
| 84 | services_home_fina_fina | Financial Audit Services | Services | 112 | 23 | 20 |
| 85 | services_home_hi16880410_hiri | Hiring of Earth Moving Equipments, Material Handling Equipments and Cr | Services | 111 | 24 | 16 |
| 86 | services_home_hous_pe23467761 | Pest and Animal Control Service | Services | 111 | 15 | 8 |
| 87 | services_home_in18800582 | INTEGRATED SECURITY SURVEILLANCE SYSTEM SERVICE | Services | 107 | 12 | 13 |
| 88 | home_prin_phot_came_ds07048124 | Dslr / Compact / Handheld Camcorder Or Video Cameras (V2) | Goods | 102 | 21 | 5 |
| 89 | home_ve66014551_tran_tire_pneu | Pneumatic Tyres for Commercial Vehicles | Goods | 102 | 19 | 10 |
| 90 | home_dist_indu_puri_ropl | RO Plant with Genset and Trolley | Goods | 101 | 25 | 9 |
| 91 | services_home_an05563325_annu | Annual Maintenance service-AIR CONDITIONER | Services | 99 | 4 | 3 |
| 92 | services_home_good_go02585026 | Goods Transportation service | Services | 98 | 16 | 5 |
| 93 | services_home_le25103188_le65544267 | Leasing in of Commercial Properties | Services | 95 | 10 | 4 |
| 94 | services_home_op43301481_op55734076 | Operation And Maintenance Of Lifts (Elevators) | Services | 94 | 13 | 9 |
| 95 | services_home_te45240781 | Tentage Service Lumpsum Based | Services | 94 | 22 | 14 |
| 96 | services_home_test_sele | Selection of Laboratories for Testing of Products/Material | Services | 94 | 16 | 11 |
| 97 | home_mate_mate_indu_stee | Steel Wheelbarrows | Goods | 92 | 10 | 6 |
| 98 | home_prin_audi_proj_2805 | Multimedia Projector (MMP) | Goods | 92 | 20 | 11 |
| 99 | services_home_fa85086605_ho53416107 | Horticulture Service | Services | 92 | 9 | 7 |
| 100 | services_home_band_inte | Internet Bandwidth and Replication Service | Services | 91 | 16 | 11 |

<details><summary>Query</summary>

```sql
with pdf as (select distinct bid_id from bid_documents where source_url like '%/showbidDocument/%'),
atc as (select distinct bid_id from bid_documents where document_type = 'ATC' and source_url not like '%/showbidDocument/%')
select row_number() over (order by count(*) desc, b.category_id) as rank, b.category_id as code,
  case b.category_id when 'home_univ_univ_univ_univ' then 'Custom item (catch-all)' when 'home_boq_boql_boql_boq' then 'BoQ (catch-all)'
    when 'services_home_cust' then 'Custom service (catch-all)' else left(mode() within group (order by regexp_replace(b.category_name, ' - .*$', '')), 70) end as name,
  case min(b.raw_data->'b_type'->>0) when '0' then 'Goods' else 'Services' end as type,
  count(*) as bids, count(pdf.bid_id) as with_pdf, count(atc.bid_id) as with_atc_file
from bids b left join pdf on pdf.bid_id = b.id left join atc on atc.bid_id = b.id
where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/B/%' group by b.category_id order by 5 desc, 2 limit 100;
```

</details>

### 1.7 Category depth

| Categories | Under 10 bids | No PDF | 30 or more PDFs | 30 or more bids with ATC file |
| --- | --- | --- | --- | --- |
| 8659 | 7808 | 5933 | 57 | 32 |

<details><summary>Query</summary>

```sql
with pdf as (select distinct bid_id from bid_documents where source_url like '%/showbidDocument/%'),
atc as (select distinct bid_id from bid_documents where document_type = 'ATC' and source_url not like '%/showbidDocument/%')
, c as (select b.category_id, count(*) n, count(pdf.bid_id) p, count(atc.bid_id) a
  from bids b left join pdf on pdf.bid_id = b.id left join atc on atc.bid_id = b.id where b.raw_data ? 'b_type' and b.gem_bid_number like 'GEM/%/B/%' group by 1)
select count(*) as categories, count(*) filter (where n < 10) as under_10_bids, count(*) filter (where p = 0) as no_pdf,
  count(*) filter (where p >= 30) as pdf_30_plus, count(*) filter (where a >= 30) as atc_file_30_plus from c;
```

</details>

## 2. Estimated value

### 2.1 Bids with PDF, by Nivid AI tier

T0 depends on the route, not the value, so it is not counted. The parsed field was empty for every goods bid here; goods values come from the PDF text. Where both exist, a check found 3,229 matches and no differences. Values under Rs. 1,000 look like placeholders. Bids without a PDF have no value at all.

| Tier | Type | Bids | From parsed field | Read from PDF text | Value under Rs. 1,000 |
| --- | --- | --- | --- | --- | --- |
| T1 | Goods | 3411 | 0 | 3411 | 19 |
| T1 | Services | 3236 | 2730 | 506 | 29 |
| T2 | Goods | 127 | 0 | 127 | 0 |
| T2 | Services | 396 | 334 | 62 | 0 |
| T3 | Goods | 36 | 0 | 36 | 0 |
| T3 | Services | 109 | 97 | 12 | 0 |
| T4 | Goods | 20 | 0 | 20 | 0 |
| T4 | Services | 82 | 66 | 16 | 0 |
| T5 | Goods | 35 | 0 | 35 | 0 |
| T5 | Services | 90 | 82 | 8 | 0 |
| Unknown | Goods | 14,290 | 0 | 0 | 0 |
| Unknown | Services | 2395 | 0 | 0 | 0 |

<details><summary>Query</summary>

```sql
with pdf as (
  select d.bid_id, coalesce(d.extracted_text, '') = '' as unread,
    coalesce(d.extracted_text, '') ~* 'Buyer\s+Added\s+Bid\s+Specific\s+ATC\s*:?\s*(\d+\s*/\s*\d+\s*)?([-–—]\s*)?Buyer\s+uploaded\s+ATC\s+document' as f,
    coalesce(d.extracted_text, '') ~* 'Buyer\s+Added\s+Bid\s+Specific\s+ATC\s*:?\s*(\d+\s*/\s*\d+\s*)?([-–—]\s*)?Buyer\s+Added\s+text\s+based\s+ATC\s+clauses' as t,
    coalesce(p.estimated_bid_value, replace(substring(d.extracted_text from
      'Estimated Bid Value(?:\s+in\s+INR\s*\([^)]*\))?\s+([0-9][0-9,]*(?:\.[0-9]+)?)(?!\s*/|[0-9])'), ',', '')::numeric) as v,
    p.estimated_bid_value is not null as parsed
  from bid_documents d left join gem_bid_particulars p on p.bid_id = d.bid_id
  where d.source_url like '%/showbidDocument/%'),
x as (
  select pdf.*, case when unread then 'PDF text not readable' when f and t then 'MIXED' when f then 'FILE' when t then 'TEXT' else 'none' end as outcome,
    case when v is null then 'Unknown' when v <= 1e7 then 'T1' when v <= 3e7 then 'T2' when v <= 5e7 then 'T3' when v <= 1e8 then 'T4' else 'T5' end as tier,
    case b.raw_data->'b_type'->>0 when '0' then 'Goods' when '1' then 'Services' end as type,
    b.attachments_scanned_at is not null as scanned
  from pdf join bids b on b.id = pdf.bid_id where b.raw_data ? 'b_type'),
atc as (select distinct bid_id from bid_documents where document_type = 'ATC' and source_url not like '%/showbidDocument/%')
select tier, type, count(*) as bids, count(*) filter (where parsed) as from_parsed_field, count(*) filter (where v is not null and not parsed) as from_pdf_text, count(*) filter (where v < 1000) as under_rs_1000
from x group by 1, 2 order by 1, 2;
```

Run in 6 parts by bid, then added up.

</details>

## 3. Buyer ATC

### 3.1 ATC outcome, by tier

Outcome is what the bid PDF declares, using the GeM Intelligence rule `ATC_SOURCE_DECLARATION_V1`. "none" means no buyer file or buyer text is declared; sampled bids in this group carry GeM's standard option clauses. REVIEW is not stored in the database, so it cannot be counted.

| Outcome | Bids | T1 | T2 | T3 | T4 | T5 | Unknown value |
| --- | --- | --- | --- | --- | --- | --- | --- |
| FILE | 7340 | 2441 | 213 | 67 | 46 | 66 | 4507 |
| MIXED | 6561 | 1463 | 174 | 42 | 26 | 36 | 4820 |
| PDF text not readable | 88 | 0 | 0 | 0 | 0 | 0 | 88 |
| TEXT | 5661 | 1256 | 72 | 20 | 12 | 14 | 4287 |
| none | 4577 | 1487 | 64 | 16 | 18 | 9 | 2983 |

<details><summary>Query</summary>

```sql
with pdf as (
  select d.bid_id, coalesce(d.extracted_text, '') = '' as unread,
    coalesce(d.extracted_text, '') ~* 'Buyer\s+Added\s+Bid\s+Specific\s+ATC\s*:?\s*(\d+\s*/\s*\d+\s*)?([-–—]\s*)?Buyer\s+uploaded\s+ATC\s+document' as f,
    coalesce(d.extracted_text, '') ~* 'Buyer\s+Added\s+Bid\s+Specific\s+ATC\s*:?\s*(\d+\s*/\s*\d+\s*)?([-–—]\s*)?Buyer\s+Added\s+text\s+based\s+ATC\s+clauses' as t,
    coalesce(p.estimated_bid_value, replace(substring(d.extracted_text from
      'Estimated Bid Value(?:\s+in\s+INR\s*\([^)]*\))?\s+([0-9][0-9,]*(?:\.[0-9]+)?)(?!\s*/|[0-9])'), ',', '')::numeric) as v,
    p.estimated_bid_value is not null as parsed
  from bid_documents d left join gem_bid_particulars p on p.bid_id = d.bid_id
  where d.source_url like '%/showbidDocument/%'),
x as (
  select pdf.*, case when unread then 'PDF text not readable' when f and t then 'MIXED' when f then 'FILE' when t then 'TEXT' else 'none' end as outcome,
    case when v is null then 'Unknown' when v <= 1e7 then 'T1' when v <= 3e7 then 'T2' when v <= 5e7 then 'T3' when v <= 1e8 then 'T4' else 'T5' end as tier,
    case b.raw_data->'b_type'->>0 when '0' then 'Goods' when '1' then 'Services' end as type,
    b.attachments_scanned_at is not null as scanned
  from pdf join bids b on b.id = pdf.bid_id where b.raw_data ? 'b_type'),
atc as (select distinct bid_id from bid_documents where document_type = 'ATC' and source_url not like '%/showbidDocument/%')
select outcome, count(*) as bids, count(*) filter (where tier = 'T1') as t1, count(*) filter (where tier = 'T2') as t2, count(*) filter (where tier = 'T3') as t3,
  count(*) filter (where tier = 'T4') as t4, count(*) filter (where tier = 'T5') as t5, count(*) filter (where tier = 'Unknown') as unknown
from x group by 1 order by 1;
```

Run in 6 parts by bid, then added up.

</details>

### 3.2 ATC files stored and missing

The database does not record "linked, not retrieved" or "failed" for a link. A missing file is a bid whose PDF declares an ATC file but has none stored. "Attachments were scanned" with no file is the closest sign of a failed download.

| Bid PDF says | Status | Bids |
| --- | --- | --- |
| No file declared in PDF | ATC file stored | 465 |
| No file declared in PDF | Not stored, attachments never scanned | 1693 |
| No file declared in PDF | Not stored, attachments were scanned | 8080 |
| PDF declares an uploaded ATC file | ATC file stored | 11,740 |
| PDF declares an uploaded ATC file | Not stored, attachments never scanned | 2140 |
| PDF declares an uploaded ATC file | Not stored, attachments were scanned | 21 |
| PDF text not readable | Not stored, attachments never scanned | 88 |

<details><summary>Query</summary>

```sql
with pdf as (
  select d.bid_id, coalesce(d.extracted_text, '') = '' as unread,
    coalesce(d.extracted_text, '') ~* 'Buyer\s+Added\s+Bid\s+Specific\s+ATC\s*:?\s*(\d+\s*/\s*\d+\s*)?([-–—]\s*)?Buyer\s+uploaded\s+ATC\s+document' as f,
    coalesce(d.extracted_text, '') ~* 'Buyer\s+Added\s+Bid\s+Specific\s+ATC\s*:?\s*(\d+\s*/\s*\d+\s*)?([-–—]\s*)?Buyer\s+Added\s+text\s+based\s+ATC\s+clauses' as t,
    coalesce(p.estimated_bid_value, replace(substring(d.extracted_text from
      'Estimated Bid Value(?:\s+in\s+INR\s*\([^)]*\))?\s+([0-9][0-9,]*(?:\.[0-9]+)?)(?!\s*/|[0-9])'), ',', '')::numeric) as v,
    p.estimated_bid_value is not null as parsed
  from bid_documents d left join gem_bid_particulars p on p.bid_id = d.bid_id
  where d.source_url like '%/showbidDocument/%'),
x as (
  select pdf.*, case when unread then 'PDF text not readable' when f and t then 'MIXED' when f then 'FILE' when t then 'TEXT' else 'none' end as outcome,
    case when v is null then 'Unknown' when v <= 1e7 then 'T1' when v <= 3e7 then 'T2' when v <= 5e7 then 'T3' when v <= 1e8 then 'T4' else 'T5' end as tier,
    case b.raw_data->'b_type'->>0 when '0' then 'Goods' when '1' then 'Services' end as type,
    b.attachments_scanned_at is not null as scanned
  from pdf join bids b on b.id = pdf.bid_id where b.raw_data ? 'b_type'),
atc as (select distinct bid_id from bid_documents where document_type = 'ATC' and source_url not like '%/showbidDocument/%')
select case when f then 'PDF declares an uploaded ATC file' when unread then 'PDF text not readable' else 'No file declared in PDF' end as declared,
  case when atc.bid_id is not null then 'ATC file stored' when scanned then 'Not stored, attachments were scanned' else 'Not stored, attachments never scanned' end as status, count(*) as bids
from x left join atc on atc.bid_id = x.bid_id group by 1, 2 order by 1, 2;
```

Run in 6 parts by bid, then added up.

</details>

### 3.3 ATC files stored: is the text ready?

| File type | Text status | Files | Bids |
| --- | --- | --- | --- |
| pdf | not read yet | 10,739 | 9806 |
| pdf | text ready | 2415 | 1862 |
| docx | not read yet | 1749 | 1721 |
| xls | not read yet | 371 | 361 |
| xlsx | text ready | 12 | 12 |
| xlsx | not read yet | 12 | 12 |
| pdf | reading failed | 4 | 4 |
| doc | not read yet | 1 | 1 |

<details><summary>Query</summary>

```sql
select lower(coalesce(substring(coalesce(file_name, source_url) from '\.([A-Za-z0-9]{2,5})$'), 'none')) as file_type,
  case when extraction_status in ('TEXT_EXTRACTED', 'OCR_COMPLETED') then 'text ready' when extraction_status = 'PENDING' then 'not read yet' else 'reading failed' end as text_status,
  count(*) as files, count(distinct bid_id) as bids
from bid_documents where document_type = 'ATC' and source_url not like '%/showbidDocument/%' group by 1, 2 order by 3 desc;
```

</details>

## 4. Other buyer documents

### 4.1 Links recorded, retrieved or not

Every recorded link has a file. Links are recorded only after a download, so links that failed or were never tried do not show here.

| Role | Links recorded | File retrieved | Not retrieved |
| --- | --- | --- | --- |
| UNCLASSIFIED | 27,359 | 27,359 | 0 |
| BID_DOCUMENT | 22,057 | 22,057 | 0 |
| OTHER | 20,154 | 20,154 | 0 |
| BUYER_ATC | 14,594 | 14,594 | 0 |
| SPECIFICATION | 12,097 | 12,097 | 0 |
| BOQ | 4272 | 4272 | 0 |
| CORRIGENDUM | 2390 | 2390 | 0 |

<details><summary>Query</summary>

```sql
select document_role, count(*) as links_recorded, count(document_object_id) as file_retrieved, count(*) - count(document_object_id) as not_retrieved
from gem_document_references group by 1 order by 2 desc;
```

</details>

### 4.2 Files by type (5 or more files)

| Document type | File type | Files | Bids | Text ready | Not read yet | Failed or other |
| --- | --- | --- | --- | --- | --- | --- |
| OTHER | pdf | 20,210 | 8186 | 2217 | 17,770 | 223 |
| TECHNICAL_SPECIFICATION | pdf | 12,062 | 9334 | 55 | 12,003 | 4 |
| BOQ | csv | 4291 | 4274 | 4275 | 16 | 0 |
| CORRIGENDUM | pdf | 3394 | 2468 | 3378 | 16 | 0 |
| GTC | none | 2580 | 2580 | 2580 | 0 | 0 |
| OTHER | xlsx | 1924 | 1917 | 29 | 1895 | 0 |
| GTC | pdf | 1859 | 1826 | 1859 | 0 | 0 |
| OTHER | csv | 901 | 900 | 900 | 1 | 0 |
| MSE_MII_DOCUMENT | pdf | 816 | 667 | 6 | 809 | 1 |
| SPECIFICATION | pdf | 686 | 619 | 686 | 0 | 0 |
| SCOPE | pdf | 544 | 473 | 544 | 0 | 0 |
| BOQ | pdf | 291 | 271 | 291 | 0 | 0 |
| SLA | pdf | 254 | 223 | 254 | 0 | 0 |
| RFP | pdf | 252 | 209 | 251 | 0 | 1 |
| OTHER | docx | 221 | 221 | 0 | 221 | 0 |
| PAYMENT_TERMS | pdf | 165 | 152 | 165 | 0 | 0 |
| TECHNICAL_SPECIFICATION | xlsx | 36 | 23 | 0 | 36 | 0 |
| OTHER | doc | 36 | 36 | 0 | 36 | 0 |
| TECHNICAL_SPECIFICATION | xls | 20 | 12 | 0 | 20 | 0 |
| BOQ | xlsx | 19 | 19 | 19 | 0 | 0 |
| PRICE_BREAKUP | xlsx | 8 | 8 | 8 | 0 | 0 |
| OTHER | none | 6 | 6 | 0 | 5 | 1 |
| TECHNICAL_SPECIFICATION | csv | 5 | 5 | 0 | 5 | 0 |

<details><summary>Query</summary>

```sql
select document_type, lower(coalesce(substring(coalesce(file_name, source_url) from '\.([A-Za-z0-9]{2,5})$'), 'none')) as file_type, count(*) as files, count(distinct bid_id) as bids,
  count(*) filter (where extraction_status in ('TEXT_EXTRACTED', 'OCR_COMPLETED')) as text_ready, count(*) filter (where extraction_status = 'PENDING') as not_read_yet,
  count(*) filter (where extraction_status not in ('TEXT_EXTRACTED', 'OCR_COMPLETED', 'PENDING')) as failed_or_other
from bid_documents where source_url not like '%/showbidDocument/%' and document_type not in ('ATC', 'TEST') group by 1, 2 having count(*) >= 5 order by 3 desc;
```

</details>

## 5. Download test

20 links, one request each, 5 seconds apart, no cookies and no retries. Files were not kept. The links came from the 58 bids with a missing ATC file whose bid PDF is on this Mac, spread evenly. B2 credentials were not in the environment, so bids with their PDF only in B2 were not sampled.

| Result | Links |
| --- | --- |
| opened directly | 17 |
| browser check | 0 |
| error | 3 |

| No. | Bid | HTTP status | Type | Size (bytes) | Result | Detail |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | GEM/2026/B/7717556 | - | - | - | error | UND_ERR_CONNECT_TIMEOUT |
| 2 | GEM/2026/B/7886163 | 200 | application/octet-stream | 77,824 | opened directly | - |
| 3 | GEM/2026/B/7937369 | 200 | application/pdf | 2,651,581 | opened directly | - |
| 4 | GEM/2026/B/7983479 | 200 | application/pdf | 3,863,805 | opened directly | - |
| 5 | GEM/2026/B/8017211 | 200 | application/pdf | 590,209 | opened directly | - |
| 6 | GEM/2026/B/8035830 | 200 | application/pdf | 155,366 | opened directly | - |
| 7 | GEM/2026/B/8050599 | 200 | application/pdf | 1,275,712 | opened directly | - |
| 8 | GEM/2026/B/8052533 | 200 | application/pdf | 3,762,677 | opened directly | - |
| 9 | GEM/2026/B/8057360 | 200 | application/pdf | 605,426 | opened directly | - |
| 10 | GEM/2026/B/8075634 | 200 | application/pdf | 417,014 | opened directly | - |
| 11 | GEM/2026/B/8079841 | - | - | - | error | UND_ERR_CONNECT_TIMEOUT |
| 12 | GEM/2026/B/8081218 | 200 | application/pdf | 156,357 | opened directly | - |
| 13 | GEM/2026/B/8081675 | 200 | application/pdf | 570,775 | opened directly | - |
| 14 | GEM/2026/B/8083768 | 200 | application/pdf | 1,196,762 | opened directly | - |
| 15 | GEM/2026/B/8102632 | 200 | application/pdf | 483,641 | opened directly | - |
| 16 | GEM/2026/B/8108876 | 200 | application/pdf | 170,507 | opened directly | - |
| 17 | GEM/2026/B/8111672 | - | - | - | error | UND_ERR_CONNECT_TIMEOUT |
| 18 | GEM/2026/B/8112079 | 200 | application/pdf | 1,132,314 | opened directly | - |
| 19 | GEM/2026/B/8123688 | 200 | application/pdf | 17,532 | opened directly | - |
| 20 | GEM/2026/B/8131267 | 200 | application/pdf | 6,986,753 | opened directly | - |

## 6. Sandarbh knowledge base

### 6.1 Procurement entries

64 of 95 catalogue entries: all tagged `procurement`, plus DFPR 2024, which is tagged `financial-rules` only. The catalogue was last reviewed on 27 September 2026. "Current" means the catalogue does not mark it superseded. "Amended later" means the base text must be read with the listed entry, which the catalogue already holds.

| Entry | Title | Version date | Status | Flag |
| --- | --- | --- | --- | --- |
| gfr-2017 | General Financial Rules, 2017 (updated up to 31.01.2026) | 2026-01-31 | current | Amended later: `gfr-rule-151-amendment-2026` (2026-05-08) |
| dfpr-2024 | Delegation of Financial Powers Rules, 2024 | 2024 booklet | current | No date in catalogue |
| manual-goods-2024 | Manual for Procurement of Goods, Second Edition 2024 | Second Edition, 2024 | current | Check: DoE memo of 09.11.2026 on abnormally low bids (table 6.3) · No date in catalogue |
| manual-works-2025 | Manual for Procurement of Works, Second Edition 2025 | Second Edition, 2025 | current | Check: DoE memo of 09.11.2026 on abnormally low bids (table 6.3) · Amended by: `doe-works-manual-amendment-2026` (2026-06-18) · No date in catalogue |
| manual-consultancy-2025 | Manual for Procurement of Consultancy Services, Second Edition 2025 | Second Edition, 2025 | current | Check: DoE memo of 09.11.2026 on abnormally low bids (table 6.3) · No date in catalogue |
| manual-non-consultancy-2025 | Manual for Procurement of Non-Consultancy Services, 2025 | 2025-06-20 | current | Check: DoE memo of 09.11.2026 on abnormally low bids (table 6.3) |
| gem-gtc-4-0 | General Terms and Conditions on GeM 4.0 (Version 1.26) | GeM 4.0, Version 1.26 | current | **Outdated.** v1.29 of 25.03.2026 is in use (table 6.2) · No date in catalogue |
| ppp-make-in-india-2024 | Public Procurement (Preference to Make in India) Order, 2017 — revised order dat | 2024-07-19 | current | Amended later: `mii-exemption-research-institutions-2025` (2025-07-08) |
| up-gem-go-2017-08-05 | GeM पोर्टल से क्रय की प्रक्रिया का निर्धारण — शासनादेश दिनांक 05.08.2017 | 2017-08-05 | current | - |
| up-gem-go-2017-08-23 | GeM पोर्टल के माध्यम से क्रय — शासनादेश दिनांक 23.08.2017 | 2017-08-23 | current | - |
| up-gem-go-2024-11-26 | GeM पोर्टल से क्रय विषयक अद्यतन निर्देश — शासनादेश दिनांक 26.11.2024 | 2024-11-26 | current | Amended later: `up-gem-go-2025-03-11` (2025-03-11) |
| up-gem-go-2025-03-11 | GeM क्रय विषयक शासनादेश दिनांक 26.11.2024 में संशोधन — शासनादेश दिनांक 11.03.202 | 2025-03-11 | current | - |
| up-gem-go-2025-07-21 | जेम पोर्टल पर Forward Auction — शासनादेश दिनांक 21.07.2025 | 2025-07-21 | current | - |
| doe-arbitration-mediation-2024 | Guidelines for Arbitration and Mediation in Contracts of Domestic Public Procure | 2024-06-03 | current | - |
| ppp-make-in-india-2017 | Public Procurement (Preference to Make in India) Order, 2017 — original order da | 2017-06-15 | superseded | - |
| ppp-make-in-india-2018 | Public Procurement (Preference to Make in India) Order, 2017 — revision dated 28 | 2018-05-28 | superseded | - |
| ppp-make-in-india-2019 | Public Procurement (Preference to Make in India) Order, 2017 — revision dated 29 | 2019-05-29 | superseded | - |
| ppp-make-in-india-2020-06 | Public Procurement (Preference to Make in India) Order, 2017 — revision dated 04 | 2020-06-04 | superseded | - |
| ppp-make-in-india-2020-09 | Public Procurement (Preference to Make in India) Order, 2017 — revised order dat | 2020-09-16 | superseded | - |
| mii-exemption-research-institutions-2025 | Make in India Order — revision of exemption limit for scientific and research in | 2025-07-08 | current | - |
| mii-clarification-local-content-2021 | Make in India Order — clarification on calculation of local content, OM dated 04 | 2021-03-04 | current | - |
| mii-faq-rti-queries | Make in India Order — frequent queries in RTI applications and response of the P | none | current | No date in catalogue |
| mii-faq-updated | Make in India Order — updated FAQs of the Public Procurement Division | none | current | No date in catalogue |
| mii-standing-committee-17th-2024 | Make in India Order — minutes of the 17th meeting of the Standing Committee on P | 2024-11-13 | current | - |
| mii-standing-committee-14th-2022 | Make in India Order — minutes of the 14th meeting of the Standing Committee on P | 2022-10-20 | current | - |
| mii-nodal-ministries-appendix-a | Make in India Order — Appendix-A: item categories and their nodal ministries/dep | none | current | No date in catalogue |
| mii-dot-telecom-2024 | Make in India — Department of Telecommunications notification of telecom product | 2024-10-21 | current | - |
| mii-meity-mobile-phones-2021 | Make in India — MeitY notification for cellular mobile phones (29.04.2020, revis | 2021-03-09 | current | Check: MeitY electronics notification of 19.11.2026 (table 6.3) |
| mii-steel-dmisp-2025 | Policy for providing preference to Domestically Manufactured Iron & Steel Produc | 2025-12-17 | current | - |
| mii-mhi-industrial-boilers-2025 | Make in India — Ministry of Heavy Industries order for industrial boilers (Class | 2025-04-29 | current | - |
| mii-mhi-automobiles-2020 | Make in India — Ministry of Heavy Industries order for automobiles and auto comp | 2020-10-10 | current | - |
| mii-dop-medical-devices-2021 | Make in India — Department of Pharmaceuticals order for medical devices (Class-I | 2021-03-25 | current | - |
| mii-mnre-renewable-energy-2018 | Make in India — MNRE order for renewable energy sector (11.12.2018) | 2018-12-11 | current | - |
| mii-defence-2020 | Make in India — Department of Defence Production re-notification (25.08.2020) | 2020-08-25 | current | - |
| mii-railways-signal-telecom-2020 | Make in India — Railway Board instructions for signal and telecom items (Class-I | 2020-06-22 | current | - |
| gfr-144xi-land-border-2020 | Restrictions under Rule 144(xi) of GFR 2017 on bidders from countries sharing a  | 2020-07-23 | superseded | - |
| gfr-144xi-amendment-2023 | Amendment to Rule 144(xi) of the General Financial Rules, 2017 (23.02.2023) | 2023-02-23 | current | - |
| gfr-144xi-order-pp4-2023 | Order (Public Procurement No. 4): restrictions under Rule 144(xi) of GFR 2017 on | 2023-02-23 | current | - |
| gfr-144xi-states-2023 | OM to State Governments on restrictions under Rule 144(xi) of GFR 2017 (11.09.20 | 2023-09-11 | current | - |
| gte-rule-161iv-consolidated-2021 | Revised consolidated instructions on Global Tender Enquiry under Rule 161(iv) of | 2021-08-03 | current | - |
| gte-relaxation-drugs-2025 | Global Tender Enquiry — relaxation for procurement of drugs (OM dated 15.01.2025 | 2025-01-15 | current | - |
| gte-relaxation-medical-devices-2025 | Global Tender Enquiry — relaxation for procurement of medical devices (OM dated  | 2025-02-17 | current | - |
| doe-debarment-guidelines-2021 | Guidelines on Debarment of firms from Bidding (02.11.2021) | 2021-11-02 | current | Amended later: `doe-debarment-amendment-2026` (2026-05-08) |
| doe-debarment-amendment-2026 | Amendment to Guidelines on Debarment — non-payment of wages or statutory dues; c | 2026-05-08 | current | - |
| gfr-rule-151-amendment-2026 | Amendment to Rule 151 (debarment) of the General Financial Rules, 2017 (08.05.20 | 2026-05-08 | current | - |
| doe-wages-code-2026 | Timely payment of wages under the Code on Wages in public procurement contracts  | 2026-05-08 | current | - |
| doe-force-majeure-2026 | Force Majeure Clause in public procurement contracts (29.04.2026) | 2026-04-29 | current | - |
| doe-works-manual-amendment-2026 | Amendment to the Manual for Procurement of Works (Second Edition 2025), 18.06.20 | 2026-06-18 | current | - |
| doe-price-variation-ppi-2026 | Use of Producer Price Indices in place of WPI in price-variation clauses (13.07. | 2026-07-13 | current | - |
| doe-consultancy-evaluation-advisory-2026 | Advisory on qualification and evaluation criteria in procurement of consultancy  | 2026-07-22 | current | Amended later: `doe-consultancy-evaluation-corrigendum-2026` (2026-09-10) |
| doe-consultancy-evaluation-corrigendum-2026 | Corrigendum to the advisory on qualification and evaluation criteria in consulta | 2026-09-10 | current | - |
| doe-gem-procurement-2021 | Procurement of Goods and Services through Government e-Marketplace (OM dated 11. | 2021-06-11 | current | - |
| doe-performance-security-2021 | Performance Security — reduction and related instructions (OM dated 30.12.2021) | 2021-12-30 | current | - |
| doe-gfr-amendment-2024-07 | Amendment to the General Financial Rules, 2017 (OM dated 10.07.2024) | 2024-07-10 | current | - |
| mse-procurement-order-2012 | Public Procurement Policy for Micro and Small Enterprises (MSEs) Order, 2012 (S. | 2012-03-23 | current | Amended later: `mse-procurement-amendment-2018` (2018-11-09), `mse-procurement-amendment-2021` (2021-08-11), `mse-procurement-amendment-2022` (2022-12-08) |
| mse-procurement-amendment-2018 | Public Procurement Policy for MSEs (Amendment) Order, 2018 — 25% target (S.O. 56 | 2018-11-09 | current | - |
| mse-procurement-amendment-2021 | Public Procurement Policy for MSEs (Amendment) Order, 2021 (S.O. 3237(E), 11.08. | 2021-08-11 | current | - |
| mse-procurement-amendment-2022 | Public Procurement Policy for MSEs (Amendment) Order, 2022 (S.O. 5745(E), 08.12. | 2022-12-08 | current | - |
| cvc-vigilance-manual-2026 | Vigilance Manual 2026 (Ninth Edition) | 2026-07-27 | current | - |
| cvc-integrity-pact-sop-2023 | Adoption and implementation of Integrity Pact — revised SOP (CVC Circular No. 04 | 2023-06-14 | current | Amended later: `cvc-integrity-pact-circular-2023-09` (2023-09-05), `cvc-integrity-pact-corrigendum-2025` (2025-04-28) |
| cvc-integrity-pact-circular-2023-09 | Integrity Pact — CVC Circular No. 09/09/23 (05.09.2023) | 2023-09-05 | current | - |
| cvc-integrity-pact-corrigendum-2025 | Integrity Pact SOP — corrigendum on sub-contracting, para 4.6 (CVC Circular No.  | 2025-04-28 | current | - |
| meity-cloud-procurement-guidelines-2026 | Guidelines for Procurement of Cloud Services, Version 2.0 (18.03.2026) | 2026-03-18 | current | - |
| up-procurement-manual-goods-2016 | Uttar Pradesh Procurement Manual (Procurement of Goods), First Edition 2016 — wi | 2016-04-01 | current | - |

Source: `datasets/core-rules/catalogue.json` in Sandarbh, filtered on `topics`, `supersedes` and `amends`.

### 6.2 GeM GTC versions found in the corpus

The blank row is copies with no version found in the first 400 characters.

| GTC version | Copies | First link date | Last link date |
| --- | --- | --- | --- |
| 1.19 | 2 |  |  |
| 1.25 | 2 | 20251001 | 20251001 |
| 1.28 | 5 | 20260119 | 20260217 |
| 1.29 | 4334 | 20260422 | 20261013 |
|  | 96 |  |  |

<details><summary>Query</summary>

```sql
select substring(extracted_text from 'Version\s+([0-9.]+)\)') as gtc_version, count(*) as copies,
  min(substring(source_url from 'date=([0-9]+)')) as first_link_date, max(substring(source_url from 'date=([0-9]+)')) as last_link_date
from (select source_url, left(extracted_text, 400) as extracted_text from bid_documents where document_type = 'GTC'/*SHARD*/) g group by 1 order by 1;
```

</details>

### 6.3 Later changes not in the catalogue

Found by web search. The official texts were not opened, so the owner must confirm each one.

| Change | Date | Affects | Source |
| --- | --- | --- | --- |
| DoE memo F.2/22/2026-PPD: bids over 30% below estimate must be examined as abnormally low | 09.11.2026 | Procurement manuals | [DoE orders page](https://doe.gov.in/orders-circulars/459), [report](https://www.staffnews.in/2026/11/amendment-to-provisions-relating-to-abnormally-low-bids.html) |
| MeitY notification on electronic products, in force six months after Gazette publication | 19.11.2026 | Make in India, electronics | [DPIIT-hosted PDF](https://www.pliwg.dpiit.gov.in/docs/guidelines/ITHW2.O/PMI_Electronics_191126.pdf) |
| Public Procurement (Applicability to suppliers of the United Kingdom) Order | 2026 | Make in India | [Secondary source](https://indusdesk.com/dpiit/questions/) |

## 7. Gaps

- **Few high-value bids.** T2 523, T3 145, T4 102, T5 125. That is thin for common-practice ranges by category and tier.
- **Value unknown** for 16,685 of 24,227 bids with a PDF.
- **Most bids have no PDF.** 24,227 of 148,194 have one. The rest are listing data only.
- **Missing ATC files:** 2,161 bids.
- **ATC text not read:** 12,872 of 15,303 stored ATC files.
- **Thin categories.** 7,808 of 8,659 have under 10 bids. Only 57 have 30 or more PDFs, and 32 have 30 or more bids with an ATC file. These counts include the catch-all codes.
- **Short time span.** Nearly all bids start between July and November 2026, so year-end buying (January to March) is missing.
- **December 2026 golden-test bids** (Madhyamik, Basic Education) are later than the last refresh and must be added by hand.
- **GTC in Sandarbh is v1.26.** It must be replaced before any GTC clause is verified.
