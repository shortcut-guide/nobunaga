//! Step 4: BPE トークナイザ（Python 版 tokenizer.py の Rust 移植、標準機能のみ）。
//! 内部表現はトークン文字列ではなく ID 列にし、学習を高速化する。
//! 合体の選択規則は Python 版と同一: 最頻ペア、同数なら最初に出現したペア
//! （Python の Counter.most_common の安定順序を再現する）。
use std::collections::HashMap;

pub const UNK: &str = "<unk>";

pub struct Bpe {
    pub merges: Vec<(u32, u32)>, // (左ID, 右ID) 学習順
    pub vocab: Vec<String>,      // ID -> トークン文字列
    pub token_to_id: HashMap<String, u32>,
}

impl Bpe {
    pub fn train(text: &str, num_merges: usize) -> Bpe {
        let chars: Vec<char> = text.chars().collect();
        let mut uniq: Vec<char> = chars.clone();
        uniq.sort_unstable();
        uniq.dedup();
        let mut vocab: Vec<String> = vec![UNK.to_string()];
        let mut token_to_id: HashMap<String, u32> = HashMap::new();
        token_to_id.insert(UNK.to_string(), 0);
        for c in &uniq {
            token_to_id.insert(c.to_string(), vocab.len() as u32);
            vocab.push(c.to_string());
        }
        let mut tokens: Vec<u32> = chars.iter().map(|c| token_to_id[&c.to_string()]).collect();
        let mut merges: Vec<(u32, u32)> = Vec::new();
        for _ in 0..num_merges {
            if tokens.len() < 2 {
                break;
            }
            // ペア数え: HashMap + 初出順リスト
            let mut counts: HashMap<(u32, u32), u32> = HashMap::new();
            let mut order: Vec<(u32, u32)> = Vec::new();
            for w in tokens.windows(2) {
                let p = (w[0], w[1]);
                let e = counts.entry(p).or_insert_with(|| {
                    order.push(p);
                    0
                });
                *e += 1;
            }
            // 最頻（同数なら初出が早いもの）
            let mut best: Option<(u32, u32)> = None;
            let mut best_freq = 0u32;
            for p in &order {
                let f = counts[p];
                if f > best_freq {
                    best_freq = f;
                    best = Some(*p);
                }
            }
            let (a, b) = match best {
                Some(p) if best_freq >= 2 => p,
                _ => break,
            };
            let merged_str = format!("{}{}", vocab[a as usize], vocab[b as usize]);
            let merged_id = vocab.len() as u32;
            token_to_id.insert(merged_str.clone(), merged_id);
            vocab.push(merged_str);
            merges.push((a, b));
            // 全体へ適用
            let mut out: Vec<u32> = Vec::with_capacity(tokens.len());
            let mut i = 0usize;
            while i < tokens.len() {
                if i + 1 < tokens.len() && tokens[i] == a && tokens[i + 1] == b {
                    out.push(merged_id);
                    i += 2;
                } else {
                    out.push(tokens[i]);
                    i += 1;
                }
            }
            tokens = out;
        }
        Bpe { merges, vocab, token_to_id }
    }

    pub fn tokenize_ids(&self, text: &str) -> Vec<u32> {
        let mut tokens: Vec<u32> = text
            .chars()
            .map(|c| self.token_to_id.get(&c.to_string()).copied().unwrap_or(0))
            .collect();
        for &(a, b) in &self.merges {
            let merged_id = self.token_to_id[&format!("{}{}", self.vocab[a as usize], self.vocab[b as usize])];
            let mut out: Vec<u32> = Vec::with_capacity(tokens.len());
            let mut i = 0usize;
            while i < tokens.len() {
                if i + 1 < tokens.len() && tokens[i] == a && tokens[i + 1] == b {
                    out.push(merged_id);
                    i += 2;
                } else {
                    out.push(tokens[i]);
                    i += 1;
                }
            }
            tokens = out;
        }
        tokens
    }

    pub fn encode(&self, text: &str) -> Vec<u32> {
        self.tokenize_ids(text)
    }

    pub fn decode(&self, ids: &[u32]) -> String {
        let mut s = String::new();
        for &id in ids {
            s.push_str(&self.vocab[id as usize]);
        }
        s.replace(UNK, "\u{fffd}")
    }

    pub fn vocab_size(&self) -> usize {
        self.vocab.len()
    }

    /// Python 版と同じ JSON 形式（{"merges": [[a,b],...], "vocab": {token: id}}）で保存。
    pub fn save(&self, path: &str) -> std::io::Result<()> {
        let mut out = String::from("{\n \"merges\": [");
        for (i, &(a, b)) in self.merges.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&format!(
                "[{}, {}]",
                json_escape(&self.vocab[a as usize]),
                json_escape(&self.vocab[b as usize])
            ));
        }
        out.push_str("],\n \"vocab\": {");
        for (i, t) in self.vocab.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&format!("{}: {}", json_escape(t), i));
        }
        out.push_str("}\n}");
        std::fs::write(path, out)
    }

    /// Python 版が保存した JSON（tokenizer_v2phase3.json 等）を読む。
    pub fn load(path: &str) -> std::io::Result<Bpe> {
        let text = std::fs::read_to_string(path)?;
        let v = Json::parse(&text);
        let merges_arr = v.get("merges").as_arr();
        let vocab_obj = v.get("vocab").as_obj();
        let mut vocab: Vec<String> = vec![String::new(); vocab_obj.len()];
        let mut token_to_id: HashMap<String, u32> = HashMap::new();
        for (tok, id) in vocab_obj {
            let id = id.as_num() as usize;
            vocab[id] = tok.clone();
            token_to_id.insert(tok.clone(), id as u32);
        }
        let mut merges = Vec::new();
        for pair in merges_arr {
            let p = pair.as_arr();
            let a = token_to_id[p[0].as_str()];
            let b = token_to_id[p[1].as_str()];
            merges.push((a, b));
        }
        Ok(Bpe { merges, vocab, token_to_id })
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// 最小限の JSON パーサ（このプロジェクトの保存形式を読むためだけのもの）。
pub enum Json {
    Null,
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn parse(text: &str) -> Json {
        let chars: Vec<char> = text.chars().collect();
        let mut pos = 0usize;
        let v = parse_value(&chars, &mut pos);
        v
    }
    pub fn get(&self, key: &str) -> &Json {
        match self {
            Json::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v).expect("key not found"),
            _ => panic!("not an object"),
        }
    }
    pub fn as_arr(&self) -> &Vec<Json> {
        match self {
            Json::Arr(a) => a,
            _ => panic!("not an array"),
        }
    }
    pub fn as_obj(&self) -> &Vec<(String, Json)> {
        match self {
            Json::Obj(o) => o,
            _ => panic!("not an object"),
        }
    }
    pub fn as_str(&self) -> &str {
        match self {
            Json::Str(s) => s,
            _ => panic!("not a string"),
        }
    }
    pub fn as_num(&self) -> f64 {
        match self {
            Json::Num(n) => *n,
            _ => panic!("not a number"),
        }
    }
}

fn skip_ws(chars: &[char], pos: &mut usize) {
    while *pos < chars.len() && chars[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn parse_value(chars: &[char], pos: &mut usize) -> Json {
    skip_ws(chars, pos);
    match chars[*pos] {
        '{' => {
            *pos += 1;
            let mut pairs = Vec::new();
            loop {
                skip_ws(chars, pos);
                if chars[*pos] == '}' {
                    *pos += 1;
                    break;
                }
                let key = match parse_value(chars, pos) {
                    Json::Str(s) => s,
                    _ => panic!("object key must be string"),
                };
                skip_ws(chars, pos);
                assert_eq!(chars[*pos], ':');
                *pos += 1;
                let val = parse_value(chars, pos);
                pairs.push((key, val));
                skip_ws(chars, pos);
                if chars[*pos] == ',' {
                    *pos += 1;
                }
            }
            Json::Obj(pairs)
        }
        '[' => {
            *pos += 1;
            let mut items = Vec::new();
            loop {
                skip_ws(chars, pos);
                if chars[*pos] == ']' {
                    *pos += 1;
                    break;
                }
                items.push(parse_value(chars, pos));
                skip_ws(chars, pos);
                if chars[*pos] == ',' {
                    *pos += 1;
                }
            }
            Json::Arr(items)
        }
        '"' => {
            *pos += 1;
            let mut s = String::new();
            loop {
                let c = chars[*pos];
                *pos += 1;
                match c {
                    '"' => break,
                    '\\' => {
                        let e = chars[*pos];
                        *pos += 1;
                        match e {
                            'n' => s.push('\n'),
                            'r' => s.push('\r'),
                            't' => s.push('\t'),
                            'u' => {
                                let hex: String = chars[*pos..*pos + 4].iter().collect();
                                *pos += 4;
                                let mut cp = u32::from_str_radix(&hex, 16).unwrap();
                                // サロゲートペア
                                if (0xD800..0xDC00).contains(&cp)
                                    && *pos + 1 < chars.len()
                                    && chars[*pos] == '\\'
                                    && chars[*pos + 1] == 'u'
                                {
                                    *pos += 2;
                                    let hex2: String = chars[*pos..*pos + 4].iter().collect();
                                    *pos += 4;
                                    let lo = u32::from_str_radix(&hex2, 16).unwrap();
                                    cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                }
                                s.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                            }
                            other => s.push(other),
                        }
                    }
                    c => s.push(c),
                }
            }
            Json::Str(s)
        }
        't' | 'f' => {
            // true/false はこの形式には現れないが Null として読み飛ばす
            while *pos < chars.len() && chars[*pos].is_alphabetic() {
                *pos += 1;
            }
            Json::Null
        }
        'n' => {
            while *pos < chars.len() && chars[*pos].is_alphabetic() {
                *pos += 1;
            }
            Json::Null
        }
        _ => {
            let start = *pos;
            while *pos < chars.len() && (chars[*pos].is_ascii_digit() || ".-+eE".contains(chars[*pos])) {
                *pos += 1;
            }
            let num: String = chars[start..*pos].iter().collect();
            Json::Num(num.parse().unwrap_or(0.0))
        }
    }
}
