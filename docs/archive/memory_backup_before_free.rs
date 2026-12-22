use limine::memory_map::{Entry, EntryType};

/// One physical page is 4 KiB.
pub const PAGE_SIZE: u64 = 4096;

/// Summary of physical memory reported by Limine.
#[derive(Debug, Clone, Copy)]
pub struct MemoryInfo {
    pub usable_regions: usize,
    pub usable_bytes: u64,
    pub reserved_bytes: u64,
}

/// Inspect the memory map without allocating or modifying physical memory.
pub fn inspect_memory_map(entries: &[&Entry]) -> MemoryInfo {
    let mut info = MemoryInfo {
        usable_regions: 0,
        usable_bytes: 0,
        reserved_bytes: 0,
    };

    for entry in entries {
        if entry.entry_type == EntryType::USABLE {
            info.usable_regions += 1;
            info.usable_bytes =
                info.usable_bytes.saturating_add(entry.length);
        } else {
            info.reserved_bytes =
                info.reserved_bytes.saturating_add(entry.length);
        }
    }

    info
}

/// Early physical page allocator.
///
/// This is a bump allocator: it allocates aligned 4 KiB pages from
/// Limine USABLE regions. It deliberately does not support freeing yet.
pub struct PageAllocator<'a> {
    entries: &'a [&'a Entry],
    region_index: usize,
    next_address: u64,
    initialized: bool,
}

impl<'a> PageAllocator<'a> {
    /// Create an allocator using Limine's memory-map entries.
    pub const fn new(entries: &'a [&'a Entry]) -> Self {
        Self {
            entries,
            region_index: 0,
            next_address: 0,
            initialized: false,
        }
    }

    /// Allocate one 4 KiB physical page.
    ///
    /// Returns the physical address of the page, or None when no
    /// suitable usable memory region remains.
    pub fn allocate_page(&mut self) -> Option<u64> {
        // Keep low physical memory out of the early allocator.
        const LOW_MEMORY_LIMIT: u64 = 0x10_0000;

        while self.region_index < self.entries.len() {
            let entry = self.entries[self.region_index];

            if entry.entry_type != EntryType::USABLE {
                self.region_index += 1;
                self.initialized = false;
                continue;
            }

            let region_end = match entry.base.checked_add(entry.length) {
                Some(end) => end,
                None => {
                    self.region_index += 1;
                    self.initialized = false;
                    continue;
                }
            };

            let candidate = if self.initialized {
                self.next_address
            } else {
                let start = entry.base.max(LOW_MEMORY_LIMIT);
                match align_up(start, PAGE_SIZE) {
                    Some(address) => address,
                    None => {
                        self.region_index += 1;
                        self.initialized = false;
                        continue;
                    }
                }
            };

            let page_end = match candidate.checked_add(PAGE_SIZE) {
                Some(end) => end,
                None => {
                    self.region_index += 1;
                    self.initialized = false;
                    continue;
                }
            };

            // Only return pages fully contained in this usable region.
            if candidate >= entry.base && page_end <= region_end {
                self.next_address = page_end;
                self.initialized = true;
                return Some(candidate);
            }

            // This region has no more complete pages.
            self.region_index += 1;
            self.initialized = false;
        }

        None
    }
}

/// Align an address upwards to the requested alignment.
fn align_up(value: u64, alignment: u64) -> Option<u64> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return None;
    }

    value
        .checked_add(alignment - 1)
        .map(|value| value & !(alignment - 1))
}
