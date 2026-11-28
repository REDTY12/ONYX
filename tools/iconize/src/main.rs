use std::ffi::{c_void, OsStr};
use std::fs;
use std::os::windows::ffi::OsStrExt;

const RT_ICON: u32 = 3;
const RT_GROUP_ICON: u32 = 14;

#[link(name = "kernel32")]
extern "system" {
    fn BeginUpdateResourceW(file: *const u16, delete_existing: i32) -> *mut c_void;
    fn UpdateResourceW(
        update: *mut c_void,
        resource_type: *const u16,
        name: *const u16,
        language: u16,
        data: *const c_void,
        size: u32,
    ) -> i32;
    fn EndUpdateResourceW(update: *mut c_void, discard: i32) -> i32;
}

fn wide(value: &str) -> Vec<u16> {
    OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn read_u16(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

fn read_u32(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ])
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        std::process::exit(1);
    }
    let exe_path = &args[1];
    let ico_path = &args[2];

    let ico = match fs::read(ico_path) {
        Ok(value) => value,
        Err(_) => std::process::exit(1),
    };
    if ico.len() < 6 || read_u16(&ico, 2) != 1 {
        std::process::exit(1);
    }
    let count = read_u16(&ico, 4) as usize;
    if count == 0 || ico.len() < 6 + count * 16 {
        std::process::exit(1);
    }

    let file_wide = wide(exe_path);
    let update = unsafe { BeginUpdateResourceW(file_wide.as_ptr(), 0) };
    if update.is_null() {
        std::process::exit(1);
    }

    let mut group: Vec<u8> = Vec::new();
    group.extend_from_slice(&0u16.to_le_bytes());
    group.extend_from_slice(&1u16.to_le_bytes());
    group.extend_from_slice(&(count as u16).to_le_bytes());

    let mut entries: Vec<(u8, u8, u32, usize, u16)> = Vec::new();
    for index in 0..count {
        let base = 6 + index * 16;
        let width = ico[base];
        let height = ico[base + 1];
        let size = read_u32(&ico, base + 8) as usize;
        let offset = read_u32(&ico, base + 12) as usize;
        if offset + size > ico.len() {
            unsafe {
                EndUpdateResourceW(update, 1);
            }
            std::process::exit(1);
        }
        let image = &ico[offset..offset + size];
        let resource_id = (index + 1) as u16;
        let ok = unsafe {
            UpdateResourceW(
                update,
                RT_ICON as *const u16,
                resource_id as usize as *const u16,
                0,
                image.as_ptr() as *const c_void,
                image.len() as u32,
            )
        };
        if ok == 0 {
            unsafe {
                EndUpdateResourceW(update, 1);
            }
            std::process::exit(1);
        }
        entries.push((width, height, size as u32, offset, resource_id));
    }

    for (width, height, size, _offset, resource_id) in &entries {
        group.push(*width);
        group.push(*height);
        group.push(0);
        group.push(0);
        group.extend_from_slice(&1u16.to_le_bytes());
        group.extend_from_slice(&32u16.to_le_bytes());
        group.extend_from_slice(&size.to_le_bytes());
        group.extend_from_slice(&resource_id.to_le_bytes());
    }

    let ok = unsafe {
        UpdateResourceW(
            update,
            RT_GROUP_ICON as *const u16,
            1usize as *const u16,
            0,
            group.as_ptr() as *const c_void,
            group.len() as u32,
        )
    };
    if ok == 0 {
        unsafe {
            EndUpdateResourceW(update, 1);
        }
        std::process::exit(1);
    }

    let done = unsafe { EndUpdateResourceW(update, 0) };
    if done == 0 {
        std::process::exit(1);
    }
}
