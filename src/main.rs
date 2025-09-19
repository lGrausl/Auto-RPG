//Изначальня идея была в модульности проекта что можно сделать json файл и подключать его
//И сейчас такое можно но достаточно ограниченно так как нельзя создавать свои скилл
//для этого надо было бы подключать под язык по типу lua но так как времени было маловато пришлось отказаться

//и структуры могут показатся замудрённые но эта не так просто у нас есть клас игрока который хранит данные хп за лвл, начальные скилы, мак хп в данный момент и тд
//и есть класс врага который так же хранит данные
//эти 2 класса разные

//а есть 3 класс который хранит данные важные только для боя в конкретный момент то есть текущие хп текущие статы и текущие оружие
// и создаём 3 класс и капируем туда определённые значения из класса игрока из класса врага и у нас получаются 2 класса с одинаковыми полями
// и из-за этого мы можем делать красоту по типу fight(playre, enamy) а потом fight(enamy,playre) переиспользование функци и не надо писать новые на то как атакует игрок как атакует враг
// а так же эта помагает в прокачке так как после боя мы удаляем класс player_on_fight прокачивает остновной класс и пересаздаём его, эта облегчает немного логику.

mod bonus;
mod fight;
mod json_read;
mod object_struct;
mod random_utils;

use fight::fight;
use json_read::{get_player_class, get_random_enamy, get_weapon_by_id};
use object_struct::{EnamyClass, PlayerClass, object_on_fight};
use std::process;

fn main() {
    //оснавная где создаются начальные условия (персонаж и его статы) и переходит в хаб
    println!("Игра начинается");
    println!("Введи Id класса за которого хочешь начать:");
    println!("1. Разбойник");
    println!("2. Войн");
    println!("3. Варвар");

    let mut id_class = String::new();
    std::io::stdin()
        .read_line(&mut id_class)
        .expect("Ошибка обработки введёного значения");
    let id_class_i32: i32 = id_class.trim().parse().expect("Введите корректное число");

    let mut player = get_player_class(id_class_i32);
    hab(&mut player);
}

fn hab(player: &mut PlayerClass) {
    //хаб функция в которой игрок находится вне боя и просходит прокачка смена оружия хил
    player.full_health = player.health_on_lvl;
    let mut round: i32 = 0;
    loop {
        round += 1;
        let mut enamy = get_random_enamy(); //сделал функцию в отдельном файле и функции просто что бы потом по коду не ставить лишние капирки
        let mut player_fight = object_on_fight::from_player(&player);
        player_fight.health = player.full_health;
        let mut enamy_fight = object_on_fight::from_enamy(&enamy);
        let mut attake_player = true;

        println!(
            "{}\nХП: {}\nСила: {}\nЛовкость: {}\nВыносливость: {}\nОружие: {} [урон: {}, Тип атаки: {}]",
            player_fight.name,
            player_fight.health,
            player_fight.strength,
            player_fight.agility,
            player_fight.endurance,
            player_fight.weapon.name,
            player_fight.weapon.damage,
            player_fight.weapon.type_damage,
        );

        let player_won = fight(
            &mut player_fight,
            &mut enamy_fight,
            &mut attake_player,
            &mut round,
        ); //функция боя
        if round == 5 {
            println!("Игрок выйграл");
            let mut input = String::new();
            std::io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");
            break;
        } else {
            if player_won {
                println!("Игрок победил!");
                // Полное восстановление здоровья
                player.full_health += player.health_on_lvl;
                up_lvl(player, &mut enamy);
            } else {
                println!("Игрок проиграл. Игра окончена.");
                println!("1.Началь заново");
                println!("2.Закрыть игру");

                let mut input = String::new();
                std::io::stdin()
                    .read_line(&mut input)
                    .expect("Failed to read line");
                let input_i32: i32 = input.trim().parse().expect("Введите корректное число");
                if input_i32 == 1 {
                    main();
                } else {
                    break;
                }
            }
        }
    }
}

fn up_lvl(player: &mut PlayerClass, enamy: &mut EnamyClass)
// повышение лвл, смена оружия, и
{
    if player.pumping_branch[0] + player.pumping_branch[1] + player.pumping_branch[2] < 4 {
        println!("Какой класс хочешь прокачать");
        println!("1:Разбойник");
        println!("2:Войн");
        println!("3:Варвар");

        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let input_i32: i32 = input.trim().parse().expect("Введите корректное число");

        match input_i32 {
            //тут ступенчито расчитываем прокачку скила так замудрённо так как требуется прокачка типа "тетрис" условно варвар:1 рыцарь:2
            // но из за вида хранения способнойстей как бы линейную пришлось такое мудрить p.s да с двухмерным массивом было бы намного проще
            1 => {
                if player.pumping_branch[0] == 0 {
                    player.skills[0] = 1;
                } else {
                    player.skills[0] += 1;
                }
                player.pumping_branch[0] += 1;
            }
            2 => {
                if player.pumping_branch[1] == 0 {
                    player.skills[1] = 4;
                } else {
                    player.skills[1] += 1;
                }
                player.pumping_branch[0] += 1;
            }
            3 => {
                if player.pumping_branch[2] == 0 {
                    player.skills[2] = 4;
                } else {
                    player.skills[2] += 1;
                }
                player.pumping_branch[0] += 1;
            }
            _ => {
                println!("нету такого класса ");
            }
        }
    }

    let mut input = String::new();
    let weapon = get_weapon_by_id(enamy.drop_weapons_id);
    println!("хотите сменить оружие на {} \n1:да \n2:нет", weapon.name);
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let input_i32: i32 = input.trim().parse().expect("Введите корректное число");

    if input_i32 == 1 {
        player.weapon = weapon;
    }
}
