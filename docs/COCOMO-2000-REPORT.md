# COCOMO II.2000 & COCOMO 81 Engineering Report — `RX Pharmacy`

- **Repository:** https://github.com/cyberia-org/rx-pharmacy
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/rx-pharmacy/cocomo.html
- **Reference:** [Google Maps listing](https://maps.app.goo.gl/KeLMDsm7sgV675FG7?g_st=ac)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 195 | 7 | 2 | **186** |
| Rust (`crates/*`) | 4 | 194 | 22 | 5 | **167** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 4 | 39 | 9 | 0 | **30** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **413** |
| **All Tracked Text Total** | **16** | — | — | — | **464** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.413$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.413 | 0.95 | 144.1 | 2.45 | 0.39 | **$10,676** | **9,07,419** |
| Basic COCOMO 81 — Semi-Detached | 0.413 | 1.11 | 169.4 | 2.60 | 0.43 | **$12,543** | **10,66,190** |
| COCOMO II.2000 — Nominal | 0.413 | 1.11 | 169.0 | 3.80 | 0.29 | **$12,515** | **10,63,792** |
| COCOMO II.2000 — Classical Calibrated | 0.413 | 0.55 | 83.7 | 3.06 | 0.18 | **$6,202** | **5,27,135** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.413 | 0.26 | 39.2 | 2.48 | 0.10 | **$2,905** | **2,46,926** |

### B. All Tracked Text ($K = 0.464$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.464 | 1.07 | 162.9 | 2.57 | 0.42 | **$12,064** | **10,25,426** |
| Basic COCOMO 81 — Semi-Detached | 0.464 | 1.27 | 193.0 | 2.72 | 0.47 | **$14,291** | **12,14,705** |
| COCOMO II.2000 — Nominal | 0.464 | 1.26 | 192.1 | 3.95 | 0.32 | **$14,225** | **12,09,112** |
| COCOMO II.2000 — Classical Calibrated | 0.464 | 0.62 | 94.4 | 3.18 | 0.20 | **$6,988** | **5,93,997** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.464 | 0.29 | 43.9 | 2.56 | 0.11 | **$3,249** | **2,76,200** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **413 SLOC** (`10` files) | **464 SLOC** (`16` files) |
| **COCOMO II.2000 — Nominal** | **1.11 PM** · 3.80 mo · **$12,515** (`10,63,792 INR`) | 1.26 PM · 3.95 mo · **$14,225** (`12,09,112 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.55 PM** · 3.06 mo · **$6,202** (`5,27,135 INR`) | 0.62 PM · 3.18 mo · **$6,988** (`5,93,997 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.26 PM** · 2.48 mo · **$2,905** (`2,46,926 INR`) | 0.29 PM · 2.56 mo · **$3,249** (`2,76,200 INR`) |

---

## 4. AI Tools (Pro LLM) & 2-Laptop Depreciation Cost Analysis (USD & INR)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (3.8% pro-rata HW) | $13 / 1,131 | $1 / 84 | **$14** | **1,214** | **434x** | **203x** | 99.51% |
| COCOMO II.2000 AI-Tools (2.48 mo, full 2 laptops) | $13 / 1,131 | $65 / 5,503 | **$78** | **6,634** | **79x** | **37x** | 97.31% |
| COCOMO II.2000 Classical (3.06 mo, full 2 laptops) | $13 / 1,131 | $80 / 6,807 | **$93** | **7,938** | **66x** | **31x** | 96.79% |
| Full 100% CapEx Upper Bound (3.8% of $941 / 80,000 INR) | $13 / 1,131 | $35 / 3,015 | **$49** | **4,146** | **127x** | **60x** | 98.32% |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **3** attributed AI session(s) and enriched via `gh` for `cyberia-org/rx-pharmacy`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/rx-pharmacy`](https://github.com/cyberia-org/rx-pharmacy) (Public, `300 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **3** |
| **Deduplicated Brain Data** | **1.07 MB** (`1,095.0 KB`) |
| **Raw Brain On-Disk Footprint** | 1.58 MB (`1,614.1 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **33,596** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `2.65 KB/SLOC` (`81.3 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `3.65x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$2,905** (`2,46,926 INR`, `0.26 PM`) |
| **Brain-Weighted Pro LLM Allocation (1.26% share)** | **$4** (`377 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 234.5 KB | 0.23 MB | 21.4% |
| Steps, Tasks & Messages | 58.3 KB | 0.06 MB | 5.3% |
| Scratch Scripts (`scratch/`) | 335.8 KB | 0.33 MB | 30.7% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 466.3 KB | 0.46 MB | 42.6% |

<!-- END_BRAIN_DATA_ADDENDUM -->
