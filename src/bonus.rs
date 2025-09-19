// здесь хранятся скиллы и врага и игрока
// такое решение было так как враги могут использовать способности игрока, и я решил не разграничивать способности
use crate::json_read::get_weapon_by_id;
use crate::object_struct::object_on_fight;

pub fn bonus(attacker: &mut object_on_fight, target: &mut object_on_fight, round: &mut i32) {
    for i in 0..attacker.skills.len() {
        match attacker.skills[i] {
            1 => hidden_attack_id1(attacker, target, round),
            2 => {
                bonus_agility_id2(attacker);
                attacker.skills[i] = 0;
            }
            3 => poison_id4(attacker, round),
            4 => rush_to_action_id4(attacker, round),
            5 => shield_id5(attacker, target),
            6 => {
                bonus_strength_id6(attacker);
                attacker.skills[i] = 0;
            }
            7 => rage_id7(attacker, round),
            8 => stone_skill_id8(attacker, target),
            9 => {
                bonus_endurance_id9(attacker);
                attacker.skills[i] = 0;
            }
            20 => crushing_damage_id20(target),
            21 => crushing_damage_id21(target),
            22 => fiery_breath_id22(attacker, round),
            _ => println!(""),
        }
    }
}

fn hidden_attack_id1(
    attacker: &mut object_on_fight,
    target: &mut object_on_fight,
    round: &mut i32,
) {
    if attacker.agility > target.agility {
        attacker.bonus_damage += 1;
    }
}

fn bonus_agility_id2(attacker: &mut object_on_fight) {
    attacker.agility += 1;
}

fn poison_id4(attacker: &mut object_on_fight, round: &mut i32) {
    attacker.bonus_damage += *round - 1;
}

fn rush_to_action_id4(attacker: &mut object_on_fight, round: &mut i32) {
    if *round == 1 {
        attacker.weapon.damage *= 2;
    } else {
        attacker.weapon = get_weapon_by_id(attacker.weapon.id);
    }
}

fn shield_id5(attacker: &mut object_on_fight, target: &mut object_on_fight) {
    if attacker.strength > target.strength {
        target.bonus_damage -= 3;
    }
}

fn bonus_strength_id6(attacker: &mut object_on_fight) {
    attacker.strength += 1;
}

fn rage_id7(attacker: &mut object_on_fight, round: &mut i32) {
    if *round < 3 {
        attacker.bonus_damage += 2;
    } else {
        attacker.bonus_damage -= 1;
    }
}

fn stone_skill_id8(attacker: &mut object_on_fight, target: &mut object_on_fight) {
    target.bonus_damage -= attacker.endurance;
}

fn bonus_endurance_id9(attacker: &mut object_on_fight) {
    attacker.strength += 1;
}

fn crushing_damage_id20(target: &mut object_on_fight) {
    if target.weapon.type_damage == 2 {
        target.bonus_damage += target.weapon.damage + target.strength;
    }
}

fn crushing_damage_id21(target: &mut object_on_fight) {
    if target.weapon.type_damage == 1 {
        target.bonus_damage -= target.weapon.damage;
    }
}

fn fiery_breath_id22(attacker: &mut object_on_fight, round: &mut i32) {
    if *round % 3 == 0 {
        attacker.bonus_damage += 3;
    }
}
