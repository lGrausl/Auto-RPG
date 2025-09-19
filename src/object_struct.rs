//здесь описание структу игрока, врага, оружия, и игрока в бою
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Weapon {
    pub id: i32,
    pub name: String,
    pub damage: i32,
    pub type_damage: i32,
    //тип урона p.s напоминалка какое значение какой тип урона
    //1 - рубящий
    //2 - дробящий
    //3 = колющий
}

impl Default for Weapon {
    fn default() -> Self {
        Weapon {
            id: 0,
            name: "".to_string(),
            damage: 0,
            type_damage: 0,
        }
    }
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub struct PlayerClass {
    pub id: i32,
    pub name: String,
    pub health_on_lvl: i32,
    pub start_weapons_id: i32,
    pub skills: [i32; 3],
    pub pumping_branch: [i32; 3],
    #[serde(default)]
    pub strength: i32,
    #[serde(default)]
    pub agility: i32,
    #[serde(default)]
    pub endurance: i32,
    #[serde(default)]
    pub health: i32,
    #[serde(default)]
    pub full_health: i32,
    #[serde(skip)]
    pub weapon: Weapon,
}

#[derive(Deserialize, Debug)]
pub struct EnamyClass {
    pub id: i32,
    pub name: String,
    pub health: i32,
    pub damage: i32,
    pub strength: i32,
    pub agility: i32,
    pub endurance: i32,
    pub skills: [i32; 3],
    pub pumping_branch: [i32; 3],
    pub drop_weapons_id: i32,
    #[serde(skip)]
    pub weapon: Weapon,
}

#[derive(Deserialize, Debug, Clone)]
pub struct object_on_fight {
    pub name: String,
    pub health: i32,
    pub damage: i32,
    pub strength: i32,
    pub agility: i32,
    pub endurance: i32,
    pub bonus_damage: i32,
    pub skills: [i32; 3],
    #[serde(skip)]
    pub weapon: Weapon,
}

impl object_on_fight {
    pub fn from_player(player: &PlayerClass) -> Self {
        object_on_fight {
            name: player.name.clone(),
            health: player.full_health,
            damage: 0,
            strength: player.strength,
            agility: player.agility,
            endurance: player.endurance,
            bonus_damage: 0,
            skills: player.skills,
            weapon: player.weapon.clone(),
        }
    }

    pub fn from_enamy(enamy: &EnamyClass) -> Self {
        object_on_fight {
            name: enamy.name.clone(),
            health: enamy.health,
            damage: enamy.damage,
            strength: enamy.strength,
            agility: enamy.agility,
            endurance: enamy.endurance,
            bonus_damage: 0,
            skills: enamy.skills,
            weapon: enamy.weapon.clone(),
        }
    }
}
