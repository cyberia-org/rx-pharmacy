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
| Web Frontend (`web/`) | 3 | 184 | 7 | 2 | **175** |
| Rust (`crates/*`) | 4 | 194 | 22 | 5 | **167** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 4 | 39 | 9 | 0 | **30** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **402** |
| **All Tracked Text Total** | **16** | — | — | — | **453** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.402$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.402 | 0.92 | 140.1 | 2.42 | 0.38 | **$10,377** | **8,82,060** |
| Basic COCOMO 81 — Semi-Detached | 0.402 | 1.08 | 164.3 | 2.57 | 0.42 | **$12,170** | **10,34,436** |
| COCOMO II.2000 — Nominal | 0.402 | 1.08 | 164.0 | 3.76 | 0.29 | **$12,149** | **10,32,676** |
| COCOMO II.2000 — Classical Calibrated | 0.402 | 0.54 | 81.5 | 3.04 | 0.18 | **$6,032** | **5,12,741** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.402 | 0.25 | 38.2 | 2.46 | 0.10 | **$2,831** | **2,40,594** |

### B. All Tracked Text ($K = 0.453$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.453 | 1.04 | 158.8 | 2.54 | 0.41 | **$11,764** | **9,99,916** |
| Basic COCOMO 81 — Semi-Detached | 0.453 | 1.24 | 187.8 | 2.69 | 0.46 | **$13,912** | **11,82,498** |
| COCOMO II.2000 — Nominal | 0.453 | 1.23 | 187.1 | 3.92 | 0.31 | **$13,854** | **11,77,627** |
| COCOMO II.2000 — Classical Calibrated | 0.453 | 0.61 | 92.1 | 3.15 | 0.19 | **$6,818** | **5,79,559** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.453 | 0.28 | 42.9 | 2.54 | 0.11 | **$3,175** | **2,69,896** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **402 SLOC** (`10` files) | **453 SLOC** (`16` files) |
| **COCOMO II.2000 — Nominal** | **1.08 PM** · 3.76 mo · **$12,149** (`10,32,676 INR`) | 1.23 PM · 3.92 mo · **$13,854** (`11,77,627 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.54 PM** · 3.04 mo · **$6,032** (`5,12,741 INR`) | 0.61 PM · 3.15 mo · **$6,818** (`5,79,559 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.25 PM** · 2.46 mo · **$2,831** (`2,40,594 INR`) | 0.28 PM · 2.54 mo · **$3,175** (`2,69,896 INR`) |

---

## 4. AI Tools (Pro LLM) & 2-Laptop Depreciation Cost Analysis (USD & INR)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (3.7% pro-rata HW) | $13 / 1,102 | $1 / 82 | **$14** | **1,183** | **433x** | **203x** | 99.51% |
| COCOMO II.2000 AI-Tools (2.46 mo, full 2 laptops) | $13 / 1,102 | $64 / 5,462 | **$77** | **6,563** | **78x** | **37x** | 97.27% |
| COCOMO II.2000 Classical (3.04 mo, full 2 laptops) | $13 / 1,102 | $79 / 6,750 | **$92** | **7,852** | **65x** | **31x** | 96.74% |
| Full 100% CapEx Upper Bound (3.7% of $941 / 80,000 INR) | $13 / 1,102 | $35 / 2,938 | **$48** | **4,039** | **127x** | **60x** | 98.32% |
