use std::alloc::{Layout, alloc_zeroed, dealloc};
use std::cell::Cell;
use std::ptr::NonNull;
use tg_rcore_tutorial_kernel_vm::{
    AddressSpace, PageManager,
    page_table::{MmuMeta, PPN, Pte, VPN, VmFlags},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
struct Sv39;

impl MmuMeta for Sv39 {
    const P_ADDR_BITS: usize = 56;
    const PAGE_BITS: usize = 12;
    const LEVEL_BITS: &'static [usize] = &[9, 9, 9];
    const PPN_POS: usize = 10;

    fn is_leaf(value: usize) -> bool {
        value & 0b1110 != 0
    }
}

const OWNED: VmFlags<Sv39> = unsafe { VmFlags::from_raw(1 << 8) };
const DATA: VmFlags<Sv39> = unsafe { VmFlags::from_raw(0b10111) };
const PAGE: usize = 4096;

thread_local! {
    static IN_USE: Cell<usize> = const { Cell::new(0) };
    static BUDGET: Cell<usize> = const { Cell::new(usize::MAX) };
}

fn new_pages(len: usize) -> Option<NonNull<u8>> {
    if BUDGET.get() == 0 {
        return None;
    }
    let layout = Layout::from_size_align(PAGE * len, PAGE).unwrap();
    let page = NonNull::new(unsafe { alloc_zeroed(layout) })?;
    BUDGET.set(BUDGET.get() - 1);
    IN_USE.set(IN_USE.get() + len);
    Some(page)
}

fn free_pages(page: NonNull<u8>, len: usize) {
    let layout = Layout::from_size_align(PAGE * len, PAGE).unwrap();
    unsafe { dealloc(page.as_ptr(), layout) };
    IN_USE.set(IN_USE.get() - len);
}

struct Pages(NonNull<Pte<Sv39>>);

impl PageManager<Sv39> for Pages {
    fn new_root() -> Self {
        Self::try_new_root().unwrap()
    }

    fn try_new_root() -> Option<Self> {
        new_pages(1).map(|page| Self(page.cast()))
    }

    fn root_ptr(&self) -> NonNull<Pte<Sv39>> {
        self.0
    }

    fn p_to_v<T>(&self, ppn: PPN<Sv39>) -> NonNull<T> {
        NonNull::new((ppn.val() << Sv39::PAGE_BITS) as *mut T).unwrap()
    }

    fn v_to_p<T>(&self, ptr: NonNull<T>) -> PPN<Sv39> {
        PPN::new(ptr.as_ptr() as usize >> Sv39::PAGE_BITS)
    }

    fn check_owned(&self, pte: Pte<Sv39>) -> bool {
        pte.flags().contains(OWNED)
    }

    fn allocate(&mut self, len: usize, flags: &mut VmFlags<Sv39>) -> NonNull<u8> {
        self.try_allocate(len, flags).unwrap()
    }

    fn try_allocate(&mut self, len: usize, flags: &mut VmFlags<Sv39>) -> Option<NonNull<u8>> {
        *flags |= OWNED;
        new_pages(len)
    }

    fn deallocate(&mut self, pte: Pte<Sv39>, len: usize) -> usize {
        free_pages(self.p_to_v(pte.ppn()), len);
        len
    }

    fn drop_root(&mut self) {
        free_pages(self.0.cast(), 1);
    }
}

#[test]
fn releases_leaf_frames_and_empty_page_tables() {
    let mut space = AddressSpace::<Sv39, Pages>::try_new().unwrap();
    let start = VPN::new(0x10000);
    assert!(space.try_map_page(start, DATA));
    assert!(space.try_map_page(start + 1, DATA));
    assert_eq!(IN_USE.get(), 5);
    assert!(space.page_flags(start).unwrap().contains(DATA | OWNED));
    let first = space.translate::<u8>(start.base(), DATA).unwrap();
    assert_eq!(unsafe { first.as_ptr().read() }, 0);
    assert!(space.unmap_and_reclaim(start..start + 1, OWNED));
    assert_eq!(IN_USE.get(), 4);
    assert!(space.page_flags(start).is_none());
    assert!(space.page_flags(start + 1).is_some());
    assert!(space.unmap_and_reclaim(start + 1..start + 2, OWNED));
    assert_eq!(IN_USE.get(), 1);
    space.release_root();
    assert_eq!(IN_USE.get(), 0);
}

#[test]
fn rolls_back_when_allocating_a_lower_level_table_fails() {
    BUDGET.set(0);
    assert!(AddressSpace::<Sv39, Pages>::try_new().is_none());
    BUDGET.set(3);
    let mut space = AddressSpace::<Sv39, Pages>::try_new().unwrap();
    let page = VPN::new(0x10000);
    assert!(!space.try_map_page(page, DATA));
    assert_eq!(IN_USE.get(), 1);
    assert!(space.areas.is_empty());
    assert!(space.page_flags(page).is_none());
    BUDGET.set(usize::MAX);
    assert!(space.try_map_page(page, DATA));
    assert!(space.unmap_and_reclaim(page..page + 1, OWNED));
    space.release_root();
    assert_eq!(IN_USE.get(), 0);
}
