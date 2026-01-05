pub const VOWELS: &[&str] = &["a", "e", "i", "o", "u", "y"];

pub const VOWELS_GRADE: &[f32] = &[0.5, 0.5, 0.5, 0.5, 0.5, 0.5];

pub const CONSONANTS: &[&str] = &[
    "b", "c", "d", "f", "g", "h", "j", "k", "l", "m", "n", "p", "q", "r", "s", "t", "v", "w", "x",
    "z",
];

pub const CONSONANTS_GRADE: &[f32] = &[
    0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5,
    0.5,
];

pub const DOUBLE_VOWELS: &[&str] = &[
    "ai", "ao", "ae", "au", "ay", "aa", "ei", "ea", "eo", "eu", "ey", "ee", "ia", "ie", "io", "iu",
    "iy", "ii", "oa", "oe", "oi", "ou", "oy", "oo", "ua", "ue", "uo", "ui", "uy", "uu", "ya", "ye",
    "yi", "yo", "yu", "yy",
];

pub const DOUBLE_CONSONANTS: &[&str] = &[
    "bb", "bc", "bd", "bf", "bg", "bh", "bj", "bk", "bl", "bm", "bn", "bp", "bq", "br", "bs", "bt",
    "bv", "bw", "bx", "bz", "cb", "cc", "cd", "cf", "cg", "ch", "cj", "ck", "cl", "cm", "cn", "cp",
    "cq", "cr", "cs", "ct", "cv", "cw", "cx", "cz", "db", "dc", "dd", "df", "dg", "dh", "dj", "dk",
    "dl", "dm", "dn", "dp", "dq", "dr", "ds", "dt", "dv", "dw", "dx", "dz", "fb", "fc", "ff", "fd",
    "fg", "fh", "fj", "fk", "fl", "fm", "fn", "fp", "fq", "fr", "fs", "ft", "fv", "fw", "fx", "fz",
    "gb", "gc", "gd", "gf", "gg", "gh", "gj", "gk", "gl", "gm", "gn", "gp", "gq", "gr", "gs", "gt",
    "gv", "gw", "gx", "gz", "hb", "hc", "hd", "hf", "hg", "hh", "hj", "hk", "hl", "hm", "hn", "hp",
    "hq", "hr", "hs", "ht", "hv", "hw", "hx", "hz", "jb", "jc", "jd", "jf", "jg", "jh", "jj", "jk",
    "jl", "jm", "jn", "jp", "jq", "jr", "js", "jt", "jv", "jw", "jx", "jz", "kb", "kc", "kd", "kf",
    "kg", "kh", "kj", "kk", "kl", "km", "kn", "kp", "kq", "kr", "ks", "kt", "kv", "kw", "kx", "kz",
    "lb", "lc", "ld", "lf", "lg", "lh", "lj", "lk", "ll", "lm", "ln", "lp", "lq", "lr", "ls", "lt",
    "lv", "lw", "lx", "lz", "mb", "mc", "md", "mf", "mg", "mh", "mj", "mk", "ml", "mm", "mn", "mp",
    "mq", "mr", "ms", "mt", "mv", "mw", "mx", "mz", "nb", "nc", "nd", "nf", "ng", "nh", "nj", "nk",
    "nl", "nm", "nn", "np", "nq", "nr", "ns", "nt", "nv", "nw", "nx", "nz", "pb", "pc", "pd", "pf",
    "pg", "ph", "pj", "pk", "pl", "pm", "pn", "pp", "pq", "pr", "ps", "pt", "pv", "pw", "px", "pz",
    "qb", "qc", "qd", "qf", "qg", "qh", "qj", "qk", "ql", "qm", "qn", "qp", "qq", "qr", "qs", "qt",
    "qv", "qw", "qx", "qz", "rb", "rc", "rd", "rf", "rg", "rh", "rj", "rk", "rl", "rm", "rn", "rp",
    "rq", "rr", "rs", "rt", "rv", "rw", "rx", "rz", "sb", "sc", "sd", "sf", "sg", "sh", "sj", "sk",
    "sl", "sm", "sn", "sp", "sq", "sr", "ss", "st", "sv", "sw", "sx", "sz", "tb", "tc", "td", "tf",
    "tg", "th", "tj", "tk", "tl", "tm", "tn", "tp", "tq", "tr", "ts", "tt", "tv", "tw", "tx", "tz",
    "vb", "vc", "vd", "vf", "vg", "vh", "vj", "vk", "vl", "vm", "vn", "vp", "vq", "vr", "vs", "vt",
    "vv", "vw", "vx", "vz", "wb", "wc", "wd", "wf", "wg", "wh", "wj", "wk", "wl", "wm", "wn", "wp",
    "wq", "wr", "ws", "wt", "wv", "ww", "wx", "wz", "xb", "xc", "xd", "xf", "xg", "xh", "xj", "xk",
    "xl", "xm", "xn", "xp", "xq", "xr", "xs", "xt", "xv", "xw", "xx", "xz", "zb", "zc", "zd", "zf",
    "zg", "zh", "zj", "zk", "zl", "zm", "zn", "zp", "zq", "zr", "zs", "zt", "zv", "zw", "zx", "zz",
];

pub const DOUBLE_VOWELS_GRADE: f32 = 0.6;

pub const DOUBLE_CONSONANTS_GRADE: f32 = 0.8;

pub const NUMBER_OF_SYLLABLES: i32 = 2;

pub const SYLLABLE_GRADE: f32 = 0.5;

