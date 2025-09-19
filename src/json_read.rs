use crate::object_struct::{EnamyClass, PlayerClass, Weapon};
use crate::random_utils::random_in_range;
use serde_json;
use std::fs;

/// Получаем оружие по ID
pub fn get_weapon_by_id(weapon_id: i32) -> Weapon {
    let data = fs::read_to_string("weapons.json").expect("Не удалось прочитать файл weapons.json");
    let weapons: Vec<Weapon> = serde_json::from_str(&data).expect("Ошибка парсинга JSON weapons");

    weapons
        .into_iter()
        .find(|w| w.id == weapon_id)
        .expect("Оружие с таким ID не найдено")
}

/// Получаем игрока по ID класса
pub fn get_player_class(id_class_i32: i32) -> PlayerClass {
    let data =
        fs::read_to_string("playerClass.json").expect("Не удалось прочитать файл playerClass.json");
    let classes: Vec<PlayerClass> =
        serde_json::from_str(&data).expect("Ошибка парсинга JSON playe");

    let mut player = classes
        .into_iter()
        .find(|c| c.id == id_class_i32)
        .expect("Класс с таким ID не найден");

    // Генерация характеристик
    player.strength = random_in_range(1, 3);
    player.agility = random_in_range(1, 3);
    player.endurance = random_in_range(1, 3);
    player.weapon = get_weapon_by_id(player.start_weapons_id);

    player
}

/// Получаем случайного врага
pub fn get_random_enamy() -> EnamyClass {
    let data =
        fs::read_to_string("enamyClass.json").expect("Не удалось прочитать файл enamyClass.json");
    let classes: Vec<EnamyClass> = serde_json::from_str(&data).expect("Ошибка парсинга JSON enamy");

    let n = random_in_range(1, 6);
    let mut enamy = classes
        .into_iter()
        .find(|c| c.id == n)
        .expect("Класс с таким ID не найден");

    enamy
}
