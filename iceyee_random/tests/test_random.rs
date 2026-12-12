// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//
#![allow(
    clippy::needless_range_loop,
    clippy::needless_return,
    clippy::println_empty_string
)]

// Use.

use iceyee_random::Random;

// Enum.

// Trait.

// Struct.

// Function.

#[test]
pub fn test_random() {
    println!("");
    println!("测试随机数, 从[0,9]当中取值, 每次取值都是独立, 执行10_000次, 理论上预期结果是, 每个值平均命中1000次, 但是毕竟随机数存在波动, 所以预期每个值的命中次数在[900,1100]之间.");
    let mut counter: [u64; 10] = [0; 10];
    for _ in 0..10000 {
        let number: u64 = Random::next() % 10;
        counter[number as usize] += 1;
    }
    for x in 0..10 {
        print!("{}:{},   ", x, counter[x]);
        assert!(900 < counter[x] && counter[x] < 1100);
    }
    println!("");
    println!("");
    println!("测试固定种子.");
    Random::set_seed(0xFFFF);
    for x in 0..counter.len() {
        counter[x] = Random::next();
    }
    Random::set_seed(0xFFFF);
    for x in 0..counter.len() {
        assert!(Random::next() == counter[x]);
    }
    return;
}

#[test]
pub fn test_next_range() {
    println!("测试区间随机数始终位于[start, end)内.");
    Random::set_seed(0xFFFF);
    for _ in 0..10000 {
        let number: u64 = Random::next_range(10..20);
        assert!((10..20).contains(&number));
    }
    println!("测试只含一个元素的区间, 以及接近u64::MAX时不会溢出.");
    assert_eq!(Random::next_range(7..8), 7);
    assert_eq!(
        Random::next_range((u64::MAX - 1)..u64::MAX),
        u64::MAX - 1
    );
    return;
}

#[test]
#[should_panic(expected = "随机数区间不能为空")]
pub fn test_next_range_empty() {
    Random::next_range(7..7);
}
