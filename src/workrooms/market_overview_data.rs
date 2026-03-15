pub struct IndexQuote {
    pub name:       &'static str,
    pub price:      &'static str,
    pub change_pct: f64,
    pub change_pts: &'static str,
}

pub struct Mover {
    pub ticker:     &'static str,
    pub name:       &'static str,
    pub price:      f64,
    pub change_pct: f64,
}

pub struct Sector { pub name: &'static str, pub change_pct: f64 }

pub struct Breadth { pub label: &'static str, pub value: &'static str, pub note: &'static str }

pub fn indices() -> &'static [IndexQuote] { &[
    IndexQuote { name: "S&P 500",   price: "5,247.68",  change_pct:  0.84, change_pts: "+43.76"  },
    IndexQuote { name: "NASDAQ",    price: "16,428.82", change_pct:  1.02, change_pts: "+165.71" },
    IndexQuote { name: "DOW",       price: "38,996.39", change_pct:  0.34, change_pts: "+132.40" },
    IndexQuote { name: "Russell",   price: "2,082.44",  change_pct:  0.61, change_pts: "+12.68"  },
    IndexQuote { name: "VIX",       price: "13.24",     change_pct: -4.21, change_pts: "-0.58"   },
    IndexQuote { name: "10Y Yield", price: "4.42%",     change_pct:  0.68, change_pts: "+0.03"   },
]}

pub fn winners() -> &'static [Mover] { &[
    Mover { ticker: "NVDA",  name: "NVIDIA Corp.",         price:  880.10, change_pct:  8.24 },
    Mover { ticker: "SMCI",  name: "Super Micro Computer", price:  812.45, change_pct:  6.91 },
    Mover { ticker: "MSTR",  name: "MicroStrategy",        price: 1247.80, change_pct:  5.83 },
    Mover { ticker: "PLTR",  name: "Palantir Tech.",       price:   22.84, change_pct:  4.72 },
    Mover { ticker: "CRWD",  name: "CrowdStrike Holdings", price:  302.15, change_pct:  3.98 },
    Mover { ticker: "ARM",   name: "Arm Holdings plc",     price:  128.70, change_pct:  3.44 },
]}

pub fn losers() -> &'static [Mover] { &[
    Mover { ticker: "NFLX",  name: "Netflix Inc.",         price: 605.20, change_pct: -3.21 },
    Mover { ticker: "INTC",  name: "Intel Corp.",          price:  31.44, change_pct: -2.87 },
    Mover { ticker: "MU",    name: "Micron Technology",    price: 119.32, change_pct: -2.54 },
    Mover { ticker: "WBA",   name: "Walgreens Boots",      price:  17.62, change_pct: -2.31 },
    Mover { ticker: "CVS",   name: "CVS Health Corp.",     price:  55.18, change_pct: -2.18 },
    Mover { ticker: "PFE",   name: "Pfizer Inc.",          price:  27.84, change_pct: -1.94 },
]}

pub fn sectors() -> &'static [Sector] { &[
    Sector { name: "Technology",       change_pct:  1.82 },
    Sector { name: "Comm. Services",   change_pct:  0.94 },
    Sector { name: "Consumer Discr.",  change_pct:  0.71 },
    Sector { name: "Industrials",      change_pct:  0.44 },
    Sector { name: "Materials",        change_pct:  0.12 },
    Sector { name: "Healthcare",       change_pct: -0.08 },
    Sector { name: "Financials",       change_pct: -0.21 },
    Sector { name: "Energy",           change_pct: -0.38 },
    Sector { name: "Consumer Staples", change_pct: -0.52 },
    Sector { name: "Utilities",        change_pct: -0.89 },
    Sector { name: "Real Estate",      change_pct: -1.14 },
]}

pub fn breadth() -> &'static [Breadth] { &[
    Breadth { label: "Advancing",    value: "312",  note: "issues"     },
    Breadth { label: "Declining",    value: "188",  note: "issues"     },
    Breadth { label: "Unchanged",    value: "12",   note: "issues"     },
    Breadth { label: "New 52W High", value: "47",   note: "stocks"     },
    Breadth { label: "New 52W Low",  value: "8",    note: "stocks"     },
    Breadth { label: "Put / Call",   value: "0.82", note: "ratio"      },
    Breadth { label: "NYSE TICK",    value: "+423", note: "current"    },
    Breadth { label: "TRIN",         value: "0.84", note: "Arms Index" },
]}
