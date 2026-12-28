//! Собирает ресурсы exe (иконки для светлой и тёмной темы, манифест, сведения о версии) без rc.exe/windres:
//!   * MSVC — .res-файл, который link.exe принимает напрямую;
//!   * GNU  — COFF-объект с секцией .rsrc (то же, что делает windres).

use std::env;
use std::fs;
use std::path::PathBuf;

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;
const RT_MANIFEST: u16 = 24;
const LANG_NEUTRAL: u16 = 0;

struct Res {
    ty: u16,
    name: u16,
    data: Vec<u8>,
}

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return; // у macOS иконка и сведения о версии лежат в .app (packaging/macos)
    }
    for f in ["assets/logo-light.ico", "assets/logo-dark.ico", "assets/LangSwitch.manifest", "build.rs"] {
        println!("cargo:rerun-if-changed={f}");
    }
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let mut list = Vec::new();

    // Группа 1 (первая — значок exe) — чёрный логотип для светлой темы,
    // группа 2 — белый логотип для тёмной темы. Номера должны совпадать с src/windows/mod.rs.
    add_icon(&mut list, 1, "assets/logo-light.ico");
    add_icon(&mut list, 2, "assets/logo-dark.ico");

    let manifest = fs::read("assets/LangSwitch.manifest").expect("assets/LangSwitch.manifest");
    list.push(Res { ty: RT_MANIFEST, name: 1, data: manifest });

    list.push(Res { ty: RT_VERSION, name: 1, data: version_info() });

    let dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let out = if msvc {
        let mut res = Vec::new();
        push_entry(&mut res, 0, 0, &[]); // пустая запись — обязательный заголовок .res
        for r in &list {
            push_entry(&mut res, r.ty, r.name, &r.data);
        }
        let p = dir.join("langswitch.res");
        fs::write(&p, res).unwrap();
        println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
        p
    } else {
        let p = dir.join("langswitch_res.o");
        fs::write(&p, coff_object(list)).unwrap();
        p
    };
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

/// Иконка .ico: каждое изображение — RT_ICON (id сквозные), плюс каталог RT_GROUP_ICON.
fn add_icon(list: &mut Vec<Res>, group_id: u16, path: &str) {
    let ico = fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut next_id = list.iter().filter(|r| r.ty == RT_ICON).map(|r| r.name).max().unwrap_or(0) + 1;
    let mut group = Vec::new();
    group.extend_from_slice(&[0, 0, 1, 0]);
    group.extend_from_slice(&(count as u16).to_le_bytes());
    for i in 0..count {
        let e = &ico[6 + i * 16..6 + (i + 1) * 16];
        let size = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as usize;
        let off = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as usize;
        list.push(Res { ty: RT_ICON, name: next_id, data: ico[off..off + size].to_vec() });
        group.extend_from_slice(&e[..12]);
        group.extend_from_slice(&next_id.to_le_bytes());
        next_id += 1;
    }
    list.push(Res { ty: RT_GROUP_ICON, name: group_id, data: group });
}

/// COFF-объект x86-64 с одной секцией .rsrc: дерево каталогов тип → имя → язык,
/// записи данных (их адреса — релокации ADDR32NB к началу секции) и сами данные.
fn coff_object(mut list: Vec<Res>) -> Vec<u8> {
    list.sort_by_key(|r| (r.ty, r.name));
    let mut types: Vec<u16> = list.iter().map(|r| r.ty).collect();
    types.dedup();

    // Размеры: корень, каталоги типов, каталоги языков (по одному на ресурс), записи данных.
    let dir = |n: usize| 16 + 8 * n;
    let root_size = dir(types.len());
    let type_sizes: Vec<usize> = types.iter().map(|&t| dir(list.iter().filter(|r| r.ty == t).count())).collect();
    let lang_start = root_size + type_sizes.iter().sum::<usize>();
    let entries_start = lang_start + dir(1) * list.len();
    let mut data_off = entries_start + 16 * list.len();
    let mut data_offsets = Vec::new();
    for r in &list {
        data_off = (data_off + 7) & !7;
        data_offsets.push(data_off);
        data_off += r.data.len();
    }
    let mut sec = vec![0u8; data_off];

    let put16 = |s: &mut Vec<u8>, at: usize, v: u16| s[at..at + 2].copy_from_slice(&v.to_le_bytes());
    let put32 = |s: &mut Vec<u8>, at: usize, v: u32| s[at..at + 4].copy_from_slice(&v.to_le_bytes());
    let header = |s: &mut Vec<u8>, at: usize, ids: usize| put16(s, at + 14, ids as u16);

    // Корень.
    header(&mut sec, 0, types.len());
    let mut type_off = root_size;
    let mut idx = 0; // индекс ресурса в отсортированном списке
    for (ti, &t) in types.iter().enumerate() {
        put32(&mut sec, 16 + ti * 8, t as u32);
        put32(&mut sec, 16 + ti * 8 + 4, 0x8000_0000 | type_off as u32);
        let names: Vec<usize> = (0..list.len()).filter(|&i| list[i].ty == t).collect();
        header(&mut sec, type_off, names.len());
        for (ni, &i) in names.iter().enumerate() {
            debug_assert_eq!(i, idx);
            let lang_off = lang_start + dir(1) * i;
            put32(&mut sec, type_off + 16 + ni * 8, list[i].name as u32);
            put32(&mut sec, type_off + 16 + ni * 8 + 4, 0x8000_0000 | lang_off as u32);
            header(&mut sec, lang_off, 1);
            put32(&mut sec, lang_off + 16, LANG_NEUTRAL as u32);
            put32(&mut sec, lang_off + 20, (entries_start + 16 * i) as u32);
            idx += 1;
        }
        type_off += type_sizes[ti];
    }

    // Записи данных и данные.
    let mut relocs = Vec::new();
    for (i, r) in list.iter().enumerate() {
        let e = entries_start + 16 * i;
        put32(&mut sec, e, data_offsets[i] as u32); // смещение — добавка к релокации
        put32(&mut sec, e + 4, r.data.len() as u32);
        relocs.push(e as u32);
        sec[data_offsets[i]..data_offsets[i] + r.data.len()].copy_from_slice(&r.data);
    }

    // Файл: заголовок (20) + заголовок секции (40) + данные + релокации + символы + строки.
    let sec_ptr = 20 + 40;
    let reloc_ptr = sec_ptr + sec.len();
    let sym_ptr = reloc_ptr + relocs.len() * 10;
    let mut o = Vec::new();
    o.extend_from_slice(&0x8664u16.to_le_bytes()); // AMD64
    o.extend_from_slice(&1u16.to_le_bytes()); // секций
    o.extend_from_slice(&0u32.to_le_bytes()); // время
    o.extend_from_slice(&(sym_ptr as u32).to_le_bytes());
    o.extend_from_slice(&1u32.to_le_bytes()); // символов
    o.extend_from_slice(&0u16.to_le_bytes()); // опциональный заголовок
    o.extend_from_slice(&0u16.to_le_bytes()); // характеристики

    o.extend_from_slice(b".rsrc\0\0\0");
    o.extend_from_slice(&0u32.to_le_bytes()); // VirtualSize
    o.extend_from_slice(&0u32.to_le_bytes()); // VirtualAddress
    o.extend_from_slice(&(sec.len() as u32).to_le_bytes());
    o.extend_from_slice(&(sec_ptr as u32).to_le_bytes());
    o.extend_from_slice(&(reloc_ptr as u32).to_le_bytes());
    o.extend_from_slice(&0u32.to_le_bytes()); // номера строк
    o.extend_from_slice(&(relocs.len() as u16).to_le_bytes());
    o.extend_from_slice(&0u16.to_le_bytes());
    o.extend_from_slice(&0xC000_0040u32.to_le_bytes()); // данные, чтение/запись

    o.extend_from_slice(&sec);
    for r in relocs {
        o.extend_from_slice(&r.to_le_bytes());
        o.extend_from_slice(&0u32.to_le_bytes()); // символ 0 (.rsrc)
        o.extend_from_slice(&3u16.to_le_bytes()); // IMAGE_REL_AMD64_ADDR32NB
    }
    o.extend_from_slice(b".rsrc\0\0\0");
    o.extend_from_slice(&0u32.to_le_bytes()); // значение
    o.extend_from_slice(&1u16.to_le_bytes()); // секция 1
    o.extend_from_slice(&0u16.to_le_bytes()); // тип
    o.push(3); // IMAGE_SYM_CLASS_STATIC
    o.push(0); // доп. записей
    o.extend_from_slice(&4u32.to_le_bytes()); // пустая таблица строк
    o
}

fn pad4(v: &mut Vec<u8>) {
    while v.len() % 4 != 0 {
        v.push(0);
    }
}

/// Запись .res с числовыми типом и именем (заголовок 32 байта).
fn push_entry(res: &mut Vec<u8>, ty: u16, name: u16, data: &[u8]) {
    res.extend_from_slice(&(data.len() as u32).to_le_bytes());
    res.extend_from_slice(&32u32.to_le_bytes());
    res.extend_from_slice(&[0xFF, 0xFF]);
    res.extend_from_slice(&ty.to_le_bytes());
    res.extend_from_slice(&[0xFF, 0xFF]);
    res.extend_from_slice(&name.to_le_bytes());
    res.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    res.extend_from_slice(&0x1030u16.to_le_bytes()); // MOVEABLE | PURE | DISCARDABLE
    res.extend_from_slice(&0u16.to_le_bytes()); // LANG_NEUTRAL
    res.extend_from_slice(&0u32.to_le_bytes()); // Version
    res.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    res.extend_from_slice(data);
    pad4(res);
}

fn utf16z(s: &str) -> Vec<u8> {
    s.encode_utf16().chain(Some(0)).flat_map(u16::to_le_bytes).collect()
}

/// Блок VERSIONINFO: wLength, wValueLength, wType, szKey, value, children.
fn block(key: &str, value: &[u8], value_len: u16, text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0, 0];
    b.extend_from_slice(&value_len.to_le_bytes());
    b.extend_from_slice(&(text as u16).to_le_bytes());
    b.extend_from_slice(&utf16z(key));
    pad4(&mut b);
    b.extend_from_slice(value);
    for c in children {
        pad4(&mut b);
        b.extend_from_slice(c);
    }
    let len = b.len() as u16;
    b[..2].copy_from_slice(&len.to_le_bytes());
    b
}

fn version_info() -> Vec<u8> {
    let v = |k: &str| env::var(k).unwrap().parse::<u32>().unwrap();
    let (major, minor, patch) = (v("CARGO_PKG_VERSION_MAJOR"), v("CARGO_PKG_VERSION_MINOR"), v("CARGO_PKG_VERSION_PATCH"));
    let ver = format!("{major}.{minor}.{patch}.0");
    let ms = (major << 16) | minor;
    let ls = patch << 16;

    let mut fixed = Vec::new();
    for d in [0xFEEF04BDu32, 0x0001_0000, ms, ls, ms, ls, 0x3F, 0, 0x0004_0004, 1, 0, 0, 0] {
        fixed.extend_from_slice(&d.to_le_bytes());
    }

    let string = |k: &str, val: &str| {
        let data = utf16z(val);
        block(k, &data, (data.len() / 2) as u16, true, &[])
    };
    let table = block(
        "040904B0",
        &[],
        0,
        true,
        &[
            string("FileDescription", "LangSwitch - keyboard layout switcher (tap Shift/Ctrl/Alt)"),
            string("FileVersion", &ver),
            string("InternalName", "LangSwitch"),
            string("OriginalFilename", "LangSwitch.exe"),
            string("ProductName", "LangSwitch"),
            string("ProductVersion", &ver),
        ],
    );
    let sfi = block("StringFileInfo", &[], 0, true, &[table]);
    let mut tr = Vec::new();
    tr.extend_from_slice(&0x0409u16.to_le_bytes());
    tr.extend_from_slice(&1200u16.to_le_bytes());
    let var = block("Translation", &tr, 4, false, &[]);
    let vfi = block("VarFileInfo", &[], 0, true, &[var]);
    block("VS_VERSION_INFO", &fixed, fixed.len() as u16, false, &[sfi, vfi])
}
