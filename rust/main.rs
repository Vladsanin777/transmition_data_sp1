use kernel::prelude::*;
use kernel::{
    sysfs,
    sysfs_attr,
    device,
    miscdevice,
    sync::Mutex,
    str::{
        CString,
        Formatter,
    },
};

struct MappedArea {
    address: IoRaw,
    length: usize,
}

struct TransmitionDataSP1 {
    mapped_area: Mutex<Option<MappedArea>>,
    file_name: Mutex<Option<KString>>,
    kobj: KObject,
}

impl Module for TransmitionDataSP1 {
    fn init(module: &'static ThisModule) -> Result<Self> {
        let state = Box::pin_init(params![{

            let kobj = KObject::new(kernel::fmt!(NAME_MODULE),
                module, &address_mem_attr)?;

            TransmitionDataSP1 {
                mapped_area: Mutex::new(None),
                file_name: Mutex::new(None),
                kobj: kobj,
            }
        }])?;

        pr_info("init module {}\n", NAME_MODULE);

        Ok(*state)
    }
}

impl Drop for TransmitionDataSP1 {
    fn drop(&mut self) {
        pr_info!("destroy module {}\n", NAME_MODULE);
    }
}

struct AddressMemAttr;

impl Attribute for AddressMemAttr {
    type State = TransmitionDataSP1;

    fn show(state: &Self::State, buf: &mut [u8]) -> Result<usize> {
        let guard: MutexGuard<> = state.mapped_area.lock();

        let address = match &*guard {
            Some(area) => area.address,
            None => 0,
        };

        let formatter: Option<Formatter> =
                Formatter::new(buf);

        core::write!(formatter, "{:#x}\n", address).map_err(|_| EINVAL)?;

        Ok(formatter.len())
    }

    fn store(state: &Self::State, buf: &[u8]) -> Result<usize> {
        let string = core::str::from_utf8(buf).map_err(|_| EINVAL)?;

        let address: IoRaw = string.trim().parse().map_err(|_| EINVAL)?;

        let mut guard = state.mapped_area.lock();

        if let Some(area) = guard.as_mut() {
            area.address = address;
        } else {
            *guard = Some(MappedArea {
                address,
                length: default,
            });
        }

        Ok(buf.len())
    }
}

kernel::sysfs! {
    name: address_mem_attr,
    attributes: [AddressMemAttr],
}

struct LengthMemAttr;

impl Attribute for LengthMemAttr {
    type State = TransmitionDataSP1;

    fn show(state: &Self::State, buf: &mut [u8]) -> Result<usize> {
        let guard = state.mapped_area.lock();

        let length = match &*guard {
            Some(area) => area.length,
            None => 0,
        };

        let len = kernel::fmt!(buf, "{:#x}\n", length);

        Ok(len)
    }

    fn store(state: &Self::State, buf: &[u8]) -> Result<usize> {
        let string = core::str::from_utf8(buf).map_err(|_| EINVAL)?;

        let length: IoRaw = string.trim().parse().map_err(|_| EINVAL)?;

        let mut guard = state.mapped_area.lock();

        if let Some(area) = guard.as_mut() {
            area.length = length;
        } else {
            *guard = Some(MappedArea {
                address: default,
                length: length,
            });
        }

        Ok(buf.len())
    }
}

kernel::sysfs_attr! {
    name: length_mem,
    mode: 0o644,
    show:
    store:
}

module! {
    type: TransmitionDataSP1,
    name: "transmition_data_sp1_rust",
    license: "GPL",
}
