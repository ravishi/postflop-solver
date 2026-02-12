"""Integration tests mirroring examples/basic.rs"""

from postflop_solver import (
    Range,
    BetSizeOptions,
    TreeConfig,
    CardConfig,
    ActionTree,
    PostFlopGame,
)


def test_basic_solve():
    oop_range = Range.from_str(
        "66+,A8s+,A5s-A4s,AJo+,K9s+,KQo,QTs+,JTs,96s+,85s+,75s+,65s,54s"
    )
    ip_range = Range.from_str(
        "QQ-22,AQs-A2s,ATo+,K5s+,KJo+,Q8s+,J8s+,T7s+,96s+,86s+,75s+,64s+,53s+"
    )

    assert not oop_range.is_empty()
    assert not ip_range.is_empty()

    bet_sizes = BetSizeOptions("60%, e, a", "2.5x")

    tree_config = TreeConfig(
        initial_state="Turn",
        starting_pot=200,
        effective_stack=900,
        flop_bet_sizes=(bet_sizes, bet_sizes),
        turn_bet_sizes=(bet_sizes, bet_sizes),
        river_bet_sizes=(bet_sizes, bet_sizes),
    )

    assert tree_config.starting_pot == 200
    assert tree_config.effective_stack == 900

    card_config = CardConfig(
        oop_range=oop_range,
        ip_range=ip_range,
        flop="Td9d6h",
        turn="Qc",
    )

    action_tree = ActionTree(tree_config)
    game = PostFlopGame(card_config, action_tree)

    mem_usage, mem_compressed = game.memory_usage()
    assert mem_usage > 0
    assert mem_compressed > 0

    game.allocate_memory(False)

    target = 200 * 0.005  # 0.5% of pot
    exploitability = game.solve(
        max_iterations=1000,
        target_exploitability=target,
    )
    assert exploitability <= target + 0.01

    # Test private cards
    oop_cards = game.private_cards(0)
    assert len(oop_cards) > 0
    assert oop_cards[0] == "5c4c"

    # Test weights and EV
    game.cache_normalized_weights()
    equity = game.equity(0)
    ev = game.expected_values(0)
    assert len(equity) == len(oop_cards)
    assert len(ev) == len(oop_cards)

    # Test available actions
    actions = game.available_actions()
    assert "Check" in actions
    assert len(actions) == 4

    # Navigate tree
    game.play(1)  # Bet(120)
    actions = game.available_actions()
    assert "Fold" in actions
    assert "Call" in actions
    assert len(actions) == 3

    # Check strategy
    ip_cards = game.private_cards(1)
    strategy = game.strategy()
    assert len(strategy) == len(actions) * len(ip_cards)

    # Play Call, should be chance node
    game.play(1)
    assert game.is_chance_node()

    possible = game.possible_cards()
    assert len(possible) > 0

    # Go back to root
    game.back_to_root()
    assert game.history() == []


def test_range():
    r = Range()
    assert r.is_empty()

    r = Range.from_str("AA")
    assert not r.is_empty()
    assert r.get_weight_by_cards("As", "Ah") == 1.0
    assert r.get_weight_by_cards("Ks", "Kh") == 0.0

    r.set_weight_by_cards("Ks", "Kh", 0.5)
    assert r.get_weight_by_cards("Ks", "Kh") == 0.5

    data = r.raw_data()
    assert len(data) == 52 * 51 // 2


def test_exploitability_and_ev():
    oop = Range.from_str("AA,KK,QQ,AKs")
    ip = Range.from_str("JJ,TT,99,AQs")

    bet = BetSizeOptions("50%, a", "2.5x")
    tc = TreeConfig(
        initial_state="Flop",
        starting_pot=100,
        effective_stack=400,
        flop_bet_sizes=(bet, bet),
        turn_bet_sizes=(bet, bet),
        river_bet_sizes=(bet, bet),
    )
    cc = CardConfig(oop, ip, flop="Ah7d2s")
    at = ActionTree(tc)
    game = PostFlopGame(cc, at)
    game.allocate_memory(False)
    game.solve(max_iterations=500, target_exploitability=1.0)

    exp = game.exploitability()
    assert exp >= 0

    evs = game.ev()
    assert len(evs) == 2
