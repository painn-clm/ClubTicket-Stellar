#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, String};

// Các mã lỗi của contract
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidMaxTickets = 1,
    EmptyName = 2,
    EventNotFound = 3,
    SoldOut = 4,
    AlreadyRegistered = 5,
    NotOrganizer = 6,
    NoTicket = 7,
    AlreadyCheckedIn = 8,
}

// Thông tin một sự kiện
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Event {
    pub id: u64,
    pub name: String,
    pub organizer: Address,
    pub max_tickets: u32,
    pub issued: u32,
}

// Khoá lưu trữ dữ liệu: bộ đếm sự kiện, sự kiện, vé của từng người theo sự kiện
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Counter,
    Event(u64),
    Ticket(u64, Address),
}

#[contract]
pub struct ClubTicket;

// Đọc một sự kiện từ storage, không có thì báo lỗi
fn load_event(env: &Env, event_id: u64) -> Result<Event, Error> {
    env.storage()
        .persistent()
        .get::<DataKey, Event>(&DataKey::Event(event_id))
        .ok_or(Error::EventNotFound)
}

#[contractimpl]
impl ClubTicket {
    // Ban tổ chức tạo sự kiện mới, trả về mã sự kiện (bắt đầu từ 1)
    pub fn create_event(
        env: Env,
        organizer: Address,
        name: String,
        max_tickets: u32,
    ) -> Result<u64, Error> {
        organizer.require_auth();
        if name.len() == 0 {
            return Err(Error::EmptyName);
        }
        if max_tickets == 0 {
            return Err(Error::InvalidMaxTickets);
        }
        let last: u64 = env
            .storage()
            .persistent()
            .get::<DataKey, u64>(&DataKey::Counter)
            .unwrap_or(0);
        let id = last + 1;
        let event = Event {
            id,
            name,
            organizer,
            max_tickets,
            issued: 0,
        };
        env.storage().persistent().set(&DataKey::Event(id), &event);
        env.storage().persistent().set(&DataKey::Counter, &id);
        Ok(id)
    }

    // Sinh viên đăng ký lấy một vé cho sự kiện
    pub fn register_ticket(env: Env, student: Address, event_id: u64) -> Result<(), Error> {
        student.require_auth();
        let mut event = load_event(&env, event_id)?;
        let key = DataKey::Ticket(event_id, student);
        if env.storage().persistent().has(&key) {
            return Err(Error::AlreadyRegistered);
        }
        if event.issued >= event.max_tickets {
            return Err(Error::SoldOut);
        }
        event.issued += 1;
        env.storage().persistent().set(&DataKey::Event(event_id), &event);
        env.storage().persistent().set(&key, &false);
        Ok(())
    }

    // Ban tổ chức check-in một sinh viên đã có vé
    pub fn check_in(
        env: Env,
        organizer: Address,
        event_id: u64,
        student: Address,
    ) -> Result<(), Error> {
        organizer.require_auth();
        let event = load_event(&env, event_id)?;
        if event.organizer != organizer {
            return Err(Error::NotOrganizer);
        }
        let key = DataKey::Ticket(event_id, student);
        let checked_in: bool = env
            .storage()
            .persistent()
            .get::<DataKey, bool>(&key)
            .ok_or(Error::NoTicket)?;
        if checked_in {
            return Err(Error::AlreadyCheckedIn);
        }
        env.storage().persistent().set(&key, &true);
        Ok(())
    }

    // Xem thông tin một sự kiện theo mã
    pub fn get_event(env: Env, event_id: u64) -> Result<Event, Error> {
        load_event(&env, event_id)
    }

    // Xem số vé đã phát và số vé còn lại, trả về (đã phát, còn lại)
    pub fn get_ticket_counts(env: Env, event_id: u64) -> Result<(u32, u32), Error> {
        let event = load_event(&env, event_id)?;
        Ok((event.issued, event.max_tickets - event.issued))
    }

    // Kiểm tra một người đã có vé của sự kiện chưa
    pub fn has_ticket(env: Env, event_id: u64, student: Address) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::Ticket(event_id, student))
    }

    // Kiểm tra một người đã check-in sự kiện chưa
    pub fn is_checked_in(env: Env, event_id: u64, student: Address) -> bool {
        env.storage()
            .persistent()
            .get::<DataKey, bool>(&DataKey::Ticket(event_id, student))
            .unwrap_or(false)
    }
}