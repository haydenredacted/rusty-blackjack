use std::io;

use rand::seq::SliceRandom;
use rand::*;

#[derive(Copy, Clone)]
#[derive(Debug)]
enum Suit {
    Hearts,
    Spades,
    Clubs,
    Diamonds,
}

#[derive(Copy, Clone)]
#[derive(Debug)]
enum Rank {
    Ace,
    King,
    Queen,
    Jack,
    Ten,
    Nine,
    Eight,
    Seven,
    Six,
    Five,
    Four,
    Three,
    Two,
}

#[derive(Copy, Clone)]
struct Card {
    rank: Rank,
    suit: Suit,
}

struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    fn new() -> Deck {
        let mut cards: Vec<Card> = Vec::new();
        
        let suits = [Suit::Hearts, Suit::Spades, Suit::Clubs, Suit::Diamonds];
        let ranks = [Rank::Ace, Rank::King, Rank::Queen, Rank::Jack, Rank::Ten, Rank::Nine, Rank::Eight, Rank::Seven, Rank::Six, Rank::Five, Rank::Four, Rank::Three, Rank::Two];
        for suit in suits {
            for rank in ranks{
                let card = Card {
                    suit: suit,
                    rank: rank,
                };
                cards.push(card)
            }
        }
        cards.shuffle(&mut rng());
        Deck {cards: cards}
    }
    fn deal(&mut self) -> Option<Card>{
        self.cards.pop()
    }
}

fn calculate_score(hand: &Vec<Card>) -> u32 {
    let mut score: u32 = 0;
    for card in hand {
        match card.rank {
            Rank::Ace => score += 11,
            Rank::King | Rank::Queen | Rank::Jack | Rank::Ten => score += 10,
            Rank::Nine => score += 9,
            Rank::Eight => score += 8,
            Rank::Seven => score += 7,
            Rank::Six => score += 6,
            Rank::Five => score += 5,
            Rank::Four => score += 4,
            Rank::Three => score += 3,
            Rank::Two => score += 2,
        }
    }
    

    let has_ace = hand.iter().any(|card| matches!(card.rank, Rank::Ace));
    if score > 21 && has_ace {
        score -= 10;
    }
    score
}

fn player_hit(hand: &mut Vec<Card>, deck: &mut Deck) {
    hand.push(deck.deal().unwrap());
    println!("You now have:");
    for card in hand {
        println!("{:?} of {:?}", card.rank, card.suit);
    }
}

fn dealer_draw(hand: &mut Vec<Card>, deck: &mut Deck) {
    println!("The dealer draws:");
    while calculate_score(hand) < 17 {
        hand.push(deck.deal().unwrap());
        calculate_score(hand);
    }
    for card in hand {
        println!("{:?} of {:?}", card.rank, card.suit);
    }  
}

fn check_bust(hand: &mut Vec<Card>) -> bool {
    let score = calculate_score(hand);
    let mut has_busted: bool = false;
    if score > 21 {
        println!("You've busted!");
        has_busted = true;
    }
    has_busted
}

fn main() {
    
    let mut deck = Deck::new();
    let mut player_hand: Vec<Card> = Vec::new();
    let mut dealer_hand: Vec<Card> = Vec::new();
    
    player_hand.push(deck.deal().unwrap());
    player_hand.push(deck.deal().unwrap());

    dealer_hand.push(deck.deal().unwrap());
    dealer_hand.push(deck.deal().unwrap());

    println!("You draw:");
    for card in &player_hand {
        println!("{:?} of {:?}", card.rank, card.suit);
    }
    println!("");
    println!("The dealer draws:");
    println!("{:?} of {:?}", dealer_hand[0].rank, dealer_hand[0].suit);
    println!("");

    
    let mut player_busted = false;

loop {
    println!("Would you like to hit or stand?");
    let mut player_choice = String::new();
    io::stdin()
        .read_line(&mut player_choice)
        .expect("Failed to read line");

    match player_choice.trim() {
        "hit" => player_hit(&mut player_hand, &mut deck),
        "stand" => break,
        _ => println!("Please enter if you want to hit or stand.")
    }

    if check_bust(&mut player_hand) {
        player_busted = true;
        break;
    }
}

if !player_busted {
    dealer_draw(&mut dealer_hand, &mut deck);

    let player_score = calculate_score(&player_hand);
    let dealer_score = calculate_score(&dealer_hand);

    if dealer_score > 21 {
        println!("The dealer busts with a score of {}!, you win!", dealer_score);
    } else if player_score > dealer_score {
        println!("You win with a score of {}!", player_score);
    } else if dealer_score > player_score {
        println!("The dealer wins with a score of {}!", dealer_score);
    } else {
        println!("It's a tie with a score of {}!", player_score);
    }
}
}
