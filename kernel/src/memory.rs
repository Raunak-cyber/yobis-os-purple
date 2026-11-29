
use limine::memory_map::{Entry, EntryType};

/// One physical page is 4 KiB.
pub const PAGE_SIZE: u64 = 4096;

/// Keep the early allocator away from low physical memory.
const LOW_MEMORY_LIMIT: u64 = 0x10_0000;

/// Fixed capacities keep this allocator independent of heap allocation.
const TRACKING_CAPACITY: usize = 256;

/// Summary of physical memory reported by Limine.
#[derive(Debug, Clone, Copy)]
pub struct MemoryInfo {
    pub usable_regions: usize,
    pub usable_bytes: u64,
    pub reserved_bytes: u64,
}

/// Inspect the memory map without modifying physical memory.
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

/// Physical page allocator with a reusable free-page stack.
///
/// This allocator is intended for early kernel development.
/// It does not yet provide locking for multitasking.
pub struct PageAllocator<'a> {
    entries: &'a [&'a Entry],

    region_index: usize,
    next_address: u64,
    initialized: bool,

    free_pages: [u64; TRACKING_CAPACITY],
    free_len: usize,

    allocated_pages: [u64; TRACKING_CAPACITY],
    allocated_len: usize,

    total_allocations: u64,
    total_frees: u64,
}

impl<'a> PageAllocator<'a> {
    /// Create an allocator using Limine memory-map entries.
    pub const fn new(entries: &'a [&'a Entry]) -> Self {
        Self {
            entries,
            region_index: 0,
            next_address: 0,
            initialized: false,

            free_pages: [0; TRACKING_CAPACITY],
            free_len: 0,

            allocated_pages: [0; TRACKING_CAPACITY],
            allocated_len: 0,

            total_allocations: 0,
            total_frees: 0,
        }
    }

    /// Allocate one 4 KiB physical page.
    ///
    /// Returns its physical address, or None if unavailable.
    pub fn allocate_page(&mut self) -> Option<u64> {
        // Reuse a previously freed page first.
        if self.free_len > 0 {
            if self.allocated_len >= TRACKING_CAPACITY {
                return None;
            }

            self.free_len -= 1;
            let address = self.free_pages[self.free_len];

            self.allocated_pages[self.allocated_len] = address;
            self.allocated_len += 1;
            self.total_allocations =
                self.total_allocations.saturating_add(1);

            return Some(address);
        }

        // Do not allocate if our tracking table is full.
        if self.allocated_len >= TRACKING_CAPACITY {
            return None;
        }

        while self.region_index < self.entries.len() {
            let entry = self.entries[self.region_index];

            if entry.entry_type != EntryType::USABLE {
                self.advance_region();
                continue;
            }

            let region_end = match entry.base.checked_add(entry.length) {
                Some(end) => end,
                None => {
                    self.advance_region();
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
                        self.advance_region();
                        continue;
                    }
                }
            };

            let page_end = match candidate.checked_add(PAGE_SIZE) {
                Some(end) => end,
                None => {
                    self.advance_region();
                    continue;
                }
            };

            if candidate >= entry.base && page_end <= region_end {
                self.next_address = page_end;
                self.initialized = true;

                self.allocated_pages[self.allocated_len] = candidate;
                self.allocated_len += 1;
                self.total_allocations =
                    self.total_allocations.saturating_add(1);

                return Some(candidate);
            }

            self.advance_region();
        }

        None
    }

    /// Return an allocated page to the reusable pool.
    ///
    /// Returns false for an invalid, unallocated, or duplicate page.
    pub fn free_page(&mut self, address: u64) -> bool {
        if address % PAGE_SIZE != 0 {
            return false;
        }

        if self.free_len >= TRACKING_CAPACITY {
            return false;
        }

        // Confirm that the address belongs to usable physical memory.
        let belongs_to_usable_region = self.entries.iter().any(|entry| {
            if entry.entry_type != EntryType::USABLE {
                return false;
            }

            let end = match entry.base.checked_add(entry.length) {
                Some(end) => end,
                None => return false,
            };

            address >= entry.base.max(LOW_MEMORY_LIMIT)
                && address.checked_add(PAGE_SIZE)
                    .is_some_and(|page_end| page_end <= end)
        });

        if !belongs_to_usable_region {
            return false;
        }

        // Only free pages that this allocator actually allocated.
        let Some(index) = self.allocated_pages[..self.allocated_len]
            .iter()
            .position(|&page| page == address)
        else {
            return false;
        };

        self.allocated_len -= 1;

        self.allocated_pages[index] =
            self.allocated_pages[self.allocated_len];

        self.free_pages[self.free_len] = address;
        self.free_len += 1;

        self.total_frees = self.total_frees.saturating_add(1);

        true
    }

    /// Number of pages currently allocated.
    pub fn allocated_page_count(&self) -> usize {
        self.allocated_len
    }

    /// Number of pages available in the reuse pool.
    pub fn free_page_count(&self) -> usize {
        self.free_len
    }

    /// Lifetime allocation count.
    pub fn total_allocations(&self) -> u64 {
        self.total_allocations
    }

    /// Lifetime successful deallocation count.
    pub fn total_frees(&self) -> u64 {
        self.total_frees
    }

    fn advance_region(&mut self) {
        self.region_index += 1;
        self.next_address = 0;
        self.initialized = false;
    }
}

/// Align an address upwards to the requested power-of-two boundary.
fn align_up(value: u64, alignment: u64) -> Option<u64> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return None;
    }

    value
        .checked_add(alignment - 1)
        .map(|value| value & !(alignment - 1))
}
