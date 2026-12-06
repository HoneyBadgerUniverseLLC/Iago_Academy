use iago_engine::{perft, perft_checked, Error, Player, Position, MAX_PERFT_DEPTH};
fn hex(s: &str) -> u128 {
    u128::from_str_radix(s, 16).unwrap()
}
fn player(s: &str) -> Player {
    match s {
        "1" => Player::Black,
        "2" => Player::White,
        _ => panic!("invalid fixture"),
    }
}

#[test]
fn published_perft() {
    for (depth, expected) in [4, 12, 56, 244, 1396, 8200].into_iter().enumerate() {
        assert_eq!(perft(Position::new(8).unwrap(), depth as u8 + 1), expected);
    }
}

#[test]
fn python_reference_positions() {
    let mut count = 0;
    let mut passes = 0;
    let mut ends = 0;
    for line in include_str!("fixtures/python-v4.0.1.csv").lines().skip(1) {
        let f: Vec<_> = line.split(',').collect();
        let p =
            Position::from_bits(f[0].parse().unwrap(), hex(f[1]), hex(f[2]), player(f[3])).unwrap();
        assert_eq!(p.legal_moves(), hex(f[4]), "{line}");
        assert_eq!(p.is_terminal(), f[10] == "1", "{line}");
        let i: u8 = f[5].parse().unwrap();
        let q = if i != 255 {
            assert_eq!(p.flips(i), hex(f[6]), "{line}");
            p.play(i).unwrap()
        } else if p.is_terminal() {
            ends += 1;
            assert_eq!(p.pass(), Err(Error::IllegalPass));
            p
        } else {
            passes += 1;
            p.pass().unwrap()
        };
        assert_eq!(q.bits(), (hex(f[7]), hex(f[8])), "{line}");
        assert_eq!(q.turn(), player(f[9]), "{line}");
        count += 1;
    }
    assert!(count > 200 && passes > 0 && ends > 0);
    println!("{count} reference positions, {passes} forced passes, {ends} terminals");
}

#[test]
fn invalid_inputs_and_all_sizes() {
    assert_eq!(Position::new(12), Err(Error::InvalidSize));
    assert_eq!(
        Position::from_bits(8, 1, 1, Player::Black),
        Err(Error::InvalidPosition)
    );
    assert_eq!(
        Position::from_bits(6, 1 << 36, 0, Player::Black),
        Err(Error::InvalidPosition)
    );
    for n in [6, 8, 10] {
        let p = Position::new(n).unwrap();
        assert_eq!(p.score(), (2, 2));
        assert_eq!(p.legal_moves().count_ones(), 4);
        assert_eq!(p.play(255), Err(Error::IllegalMove));
        assert_eq!(p.play(0), Err(Error::IllegalMove));
        assert_eq!(p.pass(), Err(Error::IllegalPass));
        let q = p.play(p.legal_moves().trailing_zeros() as u8).unwrap();
        assert_eq!(q.score(), (4, 1));
        assert_eq!(q.turn(), Player::White);
    }
}

#[test]
fn perft_depth_is_guarded() {
    let p = Position::new(8).unwrap();
    assert_eq!(
        perft_checked(p, MAX_PERFT_DEPTH),
        Ok(perft(p, MAX_PERFT_DEPTH))
    );
    assert_eq!(
        perft_checked(p, MAX_PERFT_DEPTH + 1),
        Err(Error::DepthTooLarge)
    );
    assert_eq!(perft_checked(p, 255), Err(Error::DepthTooLarge));
}
