//тут просто расчитывает шанс попадения и расчёт урона в целом нечего сложного

use crate::bonus;
use crate::object_struct::object_on_fight;
use crate::random_utils;

pub fn fight(
    player: &mut object_on_fight,
    enamy: &mut object_on_fight,
    attak: &mut bool,
    round: &mut i32,
) -> bool {
    println!("==============[Бой №{}]==============", round);

    if *attak == true {
        if hit_calculations(player.agility, enamy.agility) {
            println!("{} Попадает по {}", player.name, enamy.name);
            damage(player, enamy, round);
        } else {
            println!("{} промахивается по {}", player.name, enamy.name);
        }
    } else {
        if hit_calculations(enamy.agility, player.agility) {
            println!("{} Попадает по {}", enamy.name, player.name);
            damage(enamy, player, round);
        } else {
            println!("{} промахивается по {}", enamy.name, player.name);
        }
    }

    *attak = !*attak;

    if player.health < 1 {
        return false;
    } else if enamy.health < 1 {
        return true;
    }

    return fight(player, enamy, attak, round);
}

fn hit_calculations(attacker: i32, target: i32) -> bool {
    if random_utils::random_in_range(1, attacker + target) > target {
        true
    } else {
        false
    }
}

fn damage(attacker: &mut object_on_fight, target: &mut object_on_fight, round: &mut i32) {
    // Рассчёт урона
    let mut total_damage =
        attacker.weapon.damage + attacker.strength + attacker.damage + attacker.bonus_damage;

    // Применение бонусов
    bonus::bonus(attacker, target, round);
    bonus::bonus(target, attacker, round);

    println!("----------------------------------------");
    println!("До атаки {} имеет HP: {}", target.name, target.health);

    // Применяем урон
    if total_damage > 0 {
        target.health -= total_damage;
    } else {
        total_damage = 0;
    }

    println!(
        "{} атакует {} с силой {}!",
        attacker.name, target.name, total_damage
    );
    println!("После атаки {} имеет HP: {}", target.name, target.health);

    // Обнуляем бонусный урон
    attacker.bonus_damage = 0;
    println!("----------------------------------------");
}
