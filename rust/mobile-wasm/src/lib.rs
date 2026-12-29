//! スマホ版 nobunaga の Rust -> WebAssembly 実装。
//! JS 版 docs/mobile/model.js の CharLM と同構成（context 3 / 埋め込み 24 / 隠れ 128、
//! tanh MLP、Adam）。wasm-bindgen は使わず、extern "C" の素朴な ABI で JS と繋ぐ
//! （依存を増やさないため）。学習データは corpus_ai.txt を埋め込む。
use nobunaga_lm::charlm::CharLm;
use nobunaga_lm::Rng;
use std::cell::RefCell;

const CORPUS: &str = include_str!("../corpus_ai.txt");

thread_local! {
    static MODEL: RefCell<Option<CharLm>> = RefCell::new(None);
    static RNG: RefCell<Rng> = RefCell::new(Rng::new(1234567));
    static GEN_BUF: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    static WEIGHTS_BUF: RefCell<Vec<u8>> = RefCell::new(Vec::new());
}

fn with_model<R>(f: impl FnOnce(&mut CharLm) -> R) -> R {
    MODEL.with(|m| {
        let mut m = m.borrow_mut();
        if m.is_none() {
            *m = Some(CharLm::new(CORPUS, 42));
        }
        f(m.as_mut().unwrap())
    })
}

/// モデルを初期化し直す（seed 固定）。語彙数を返す。
#[no_mangle]
pub extern "C" fn charlm_init() -> u32 {
    MODEL.with(|m| {
        *m.borrow_mut() = Some(CharLm::new(CORPUS, 42));
    });
    with_model(|m| m.vocab_size() as u32)
}

/// n ステップ学習し、最後の loss を返す。
#[no_mangle]
pub extern "C" fn charlm_train(n: u32) -> f32 {
    let mut loss = 0.0;
    for _ in 0..n {
        loss = RNG.with(|r| {
            let mut r = r.borrow_mut();
            with_model(|m| m.train_step(32, 0.01, &mut r))
        });
    }
    loss
}

/// 生成し、結果を内部バッファへ置く。バイト数を返す（取得は charlm_gen_ptr）。
#[no_mangle]
pub extern "C" fn charlm_generate(max_new: u32) -> u32 {
    let s = RNG.with(|r| {
        let mut r = r.borrow_mut();
        with_model(|m| m.generate("人工知能は", max_new as usize, 0.8, &mut r))
    });
    GEN_BUF.with(|b| {
        let mut b = b.borrow_mut();
        *b = s.into_bytes();
        b.len() as u32
    })
}

#[no_mangle]
pub extern "C" fn charlm_gen_ptr() -> *const u8 {
    GEN_BUF.with(|b| b.borrow().as_ptr())
}

/// 重みを内部バッファへ書き出し、バイト数を返す（取得は charlm_weights_ptr）。
#[no_mangle]
pub extern "C" fn charlm_save_weights() -> u32 {
    let bytes = with_model(|m| m.save_weights());
    WEIGHTS_BUF.with(|b| {
        let mut b = b.borrow_mut();
        *b = bytes;
        b.len() as u32
    })
}

#[no_mangle]
pub extern "C" fn charlm_weights_ptr() -> *const u8 {
    WEIGHTS_BUF.with(|b| b.borrow().as_ptr())
}

/// JS 側が書き込める作業バッファを確保し、そのポインタを返す。
#[no_mangle]
pub extern "C" fn charlm_scratch(n: u32) -> *mut u8 {
    WEIGHTS_BUF.with(|b| {
        let mut b = b.borrow_mut();
        b.resize(n as usize, 0);
        b.as_mut_ptr()
    })
}

/// charlm_scratch で受け取った重みを読み込む。成功で 1、失敗で 0。
#[no_mangle]
pub extern "C" fn charlm_load_weights(n: u32) -> u32 {
    let bytes = WEIGHTS_BUF.with(|b| b.borrow()[..n as usize].to_vec());
    with_model(|m| if m.load_weights(&bytes).is_ok() { 1 } else { 0 })
}

/// パラメータ数と学習ステップ数を返す getter 群（画面表示用）。
#[no_mangle]
pub extern "C" fn charlm_param_count() -> u32 {
    with_model(|m| m.param_count() as u32)
}

#[no_mangle]
pub extern "C" fn charlm_step() -> u32 {
    with_model(|m| m.step as u32)
}
