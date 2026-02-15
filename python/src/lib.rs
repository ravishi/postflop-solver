extern crate postflop_solver as solver;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict};

fn to_py_err(e: String) -> PyErr {
    PyValueError::new_err(e)
}

fn action_to_py(py: Python<'_>, action: solver::Action) -> Py<PyAny> {
    match action {
        solver::Action::None => "None".into_pyobject(py).unwrap().into_any().unbind(),
        solver::Action::Fold => "Fold".into_pyobject(py).unwrap().into_any().unbind(),
        solver::Action::Check => "Check".into_pyobject(py).unwrap().into_any().unbind(),
        solver::Action::Call => "Call".into_pyobject(py).unwrap().into_any().unbind(),
        solver::Action::Bet(n) => {
            let d = PyDict::new(py);
            d.set_item("Bet", n).unwrap();
            d.into_any().unbind()
        }
        solver::Action::Raise(n) => {
            let d = PyDict::new(py);
            d.set_item("Raise", n).unwrap();
            d.into_any().unbind()
        }
        solver::Action::AllIn(n) => {
            let d = PyDict::new(py);
            d.set_item("AllIn", n).unwrap();
            d.into_any().unbind()
        }
        solver::Action::Chance(c) => {
            let d = PyDict::new(py);
            d.set_item("Chance", solver::card_to_string(c).unwrap_or_default())
                .unwrap();
            d.into_any().unbind()
        }
    }
}

fn action_from_py(obj: &Bound<'_, PyAny>) -> PyResult<solver::Action> {
    if let Ok(s) = obj.extract::<String>() {
        match s.as_str() {
            "Fold" => return Ok(solver::Action::Fold),
            "Check" => return Ok(solver::Action::Check),
            "Call" => return Ok(solver::Action::Call),
            _ => return Err(PyValueError::new_err(format!("Unknown action: {}", s))),
        }
    }
    if let Ok(d) = obj.downcast::<PyDict>() {
        if let Some(v) = d.get_item("Bet")? {
            return Ok(solver::Action::Bet(v.extract()?));
        }
        if let Some(v) = d.get_item("Raise")? {
            return Ok(solver::Action::Raise(v.extract()?));
        }
        if let Some(v) = d.get_item("AllIn")? {
            return Ok(solver::Action::AllIn(v.extract()?));
        }
        if let Some(v) = d.get_item("Chance")? {
            let card_str: String = v.extract()?;
            let card = solver::card_from_str(&card_str).map_err(to_py_err)?;
            return Ok(solver::Action::Chance(card));
        }
    }
    Err(PyValueError::new_err(
        "Action must be a string ('Fold', 'Check', 'Call') or dict ({'Bet': 120})",
    ))
}

#[pyclass(name = "Range")]
struct Range {
    inner: solver::Range,
}

#[pymethods]
impl Range {
    #[new]
    fn new() -> Self {
        Range {
            inner: solver::Range::new(),
        }
    }

    #[staticmethod]
    fn from_str(s: &str) -> PyResult<Self> {
        let r: solver::Range = s.parse().map_err(to_py_err)?;
        Ok(Range { inner: r })
    }

    #[staticmethod]
    fn ones() -> Self {
        Range {
            inner: solver::Range::ones(),
        }
    }

    fn raw_data(&self) -> Vec<f32> {
        self.inner.raw_data().to_vec()
    }

    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    fn get_weight_by_cards(&self, card1: &str, card2: &str) -> PyResult<f32> {
        let c1 = solver::card_from_str(card1).map_err(to_py_err)?;
        let c2 = solver::card_from_str(card2).map_err(to_py_err)?;
        Ok(self.inner.get_weight_by_cards(c1, c2))
    }

    fn set_weight_by_cards(&mut self, card1: &str, card2: &str, weight: f32) -> PyResult<()> {
        let c1 = solver::card_from_str(card1).map_err(to_py_err)?;
        let c2 = solver::card_from_str(card2).map_err(to_py_err)?;
        self.inner.set_weight_by_cards(c1, c2, weight);
        Ok(())
    }

    fn invert(&mut self) {
        self.inner.invert();
    }

    fn clear(&mut self) {
        self.inner.clear();
    }

    fn __repr__(&self) -> String {
        format!("Range(empty={})", self.inner.is_empty())
    }
}

#[pyclass(name = "BetSizeOptions")]
struct BetSizeOptions {
    inner: solver::BetSizeOptions,
}

#[pymethods]
impl BetSizeOptions {
    #[new]
    fn new(bet: &str, raise: &str) -> PyResult<Self> {
        let inner = solver::BetSizeOptions::try_from((bet, raise)).map_err(to_py_err)?;
        Ok(BetSizeOptions { inner })
    }
}

#[pyclass(name = "DonkSizeOptions")]
struct DonkSizeOptions {
    inner: solver::DonkSizeOptions,
}

#[pymethods]
impl DonkSizeOptions {
    #[new]
    fn new(donk: &str) -> PyResult<Self> {
        let inner = solver::DonkSizeOptions::try_from(donk).map_err(to_py_err)?;
        Ok(DonkSizeOptions { inner })
    }
}

#[pyclass(name = "TreeConfig")]
struct TreeConfig {
    inner: solver::TreeConfig,
}

#[pymethods]
impl TreeConfig {
    #[new]
    #[pyo3(signature = (
        initial_state,
        starting_pot,
        effective_stack,
        flop_bet_sizes,
        turn_bet_sizes,
        river_bet_sizes,
        rake_rate = 0.0,
        rake_cap = 0.0,
        turn_donk_sizes = None,
        river_donk_sizes = None,
        add_allin_threshold = 1.5,
        force_allin_threshold = 0.15,
        merging_threshold = 0.1,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        py: Python<'_>,
        initial_state: &str,
        starting_pot: i32,
        effective_stack: i32,
        flop_bet_sizes: (Py<BetSizeOptions>, Py<BetSizeOptions>),
        turn_bet_sizes: (Py<BetSizeOptions>, Py<BetSizeOptions>),
        river_bet_sizes: (Py<BetSizeOptions>, Py<BetSizeOptions>),
        rake_rate: f64,
        rake_cap: f64,
        turn_donk_sizes: Option<Py<DonkSizeOptions>>,
        river_donk_sizes: Option<Py<DonkSizeOptions>>,
        add_allin_threshold: f64,
        force_allin_threshold: f64,
        merging_threshold: f64,
    ) -> PyResult<Self> {
        let board_state = match initial_state {
            "Flop" | "flop" => solver::BoardState::Flop,
            "Turn" | "turn" => solver::BoardState::Turn,
            "River" | "river" => solver::BoardState::River,
            _ => {
                return Err(PyValueError::new_err(
                    "initial_state must be 'Flop', 'Turn', or 'River'",
                ))
            }
        };

        let flop_oop = flop_bet_sizes.0.borrow(py);
        let flop_ip = flop_bet_sizes.1.borrow(py);
        let turn_oop = turn_bet_sizes.0.borrow(py);
        let turn_ip = turn_bet_sizes.1.borrow(py);
        let river_oop = river_bet_sizes.0.borrow(py);
        let river_ip = river_bet_sizes.1.borrow(py);

        Ok(TreeConfig {
            inner: solver::TreeConfig {
                initial_state: board_state,
                starting_pot,
                effective_stack,
                rake_rate,
                rake_cap,
                flop_bet_sizes: [flop_oop.inner.clone(), flop_ip.inner.clone()],
                turn_bet_sizes: [turn_oop.inner.clone(), turn_ip.inner.clone()],
                river_bet_sizes: [river_oop.inner.clone(), river_ip.inner.clone()],
                turn_donk_sizes: turn_donk_sizes.map(|d| d.borrow(py).inner.clone()),
                river_donk_sizes: river_donk_sizes.map(|d| d.borrow(py).inner.clone()),
                add_allin_threshold,
                force_allin_threshold,
                merging_threshold,
            },
        })
    }

    #[getter]
    fn starting_pot(&self) -> i32 {
        self.inner.starting_pot
    }

    #[getter]
    fn effective_stack(&self) -> i32 {
        self.inner.effective_stack
    }
}

#[pyclass(name = "CardConfig")]
struct CardConfig {
    inner: Option<solver::CardConfig>,
}

#[pymethods]
impl CardConfig {
    #[new]
    #[pyo3(signature = (oop_range, ip_range, flop, turn = None, river = None))]
    fn new(
        oop_range: &Range,
        ip_range: &Range,
        flop: &str,
        turn: Option<&str>,
        river: Option<&str>,
    ) -> PyResult<Self> {
        let flop_cards = solver::flop_from_str(flop).map_err(to_py_err)?;
        let turn_card = match turn {
            Some(s) => solver::card_from_str(s).map_err(to_py_err)?,
            None => solver::NOT_DEALT,
        };
        let river_card = match river {
            Some(s) => solver::card_from_str(s).map_err(to_py_err)?,
            None => solver::NOT_DEALT,
        };

        Ok(CardConfig {
            inner: Some(solver::CardConfig {
                range: [oop_range.inner.clone(), ip_range.inner.clone()],
                flop: flop_cards,
                turn: turn_card,
                river: river_card,
            }),
        })
    }
}

#[pyclass(name = "ActionTree")]
struct ActionTree {
    inner: Option<solver::ActionTree>,
}

#[pymethods]
impl ActionTree {
    #[new]
    fn new(config: &TreeConfig) -> PyResult<Self> {
        let tree = solver::ActionTree::new(config.inner.clone()).map_err(to_py_err)?;
        Ok(ActionTree { inner: Some(tree) })
    }

    fn add_line(&mut self, line: Vec<Bound<'_, PyAny>>) -> PyResult<()> {
        let actions: Vec<solver::Action> =
            line.iter().map(action_from_py).collect::<PyResult<_>>()?;
        self.inner
            .as_mut()
            .ok_or_else(|| PyValueError::new_err("ActionTree has been consumed by PostFlopGame"))?
            .add_line(&actions)
            .map_err(to_py_err)
    }

    fn remove_line(&mut self, line: Vec<Bound<'_, PyAny>>) -> PyResult<()> {
        let actions: Vec<solver::Action> =
            line.iter().map(action_from_py).collect::<PyResult<_>>()?;
        self.inner
            .as_mut()
            .ok_or_else(|| PyValueError::new_err("ActionTree has been consumed by PostFlopGame"))?
            .remove_line(&actions)
            .map_err(to_py_err)
    }

    fn invalid_terminals<'py>(&self, py: Python<'py>) -> PyResult<Vec<Vec<Py<PyAny>>>> {
        Ok(self
            .inner
            .as_ref()
            .ok_or_else(|| PyValueError::new_err("ActionTree has been consumed by PostFlopGame"))?
            .invalid_terminals()
            .into_iter()
            .map(|line| line.into_iter().map(|a| action_to_py(py, a)).collect())
            .collect())
    }
}

#[pyclass(name = "PostFlopGame")]
struct PostFlopGame {
    inner: solver::PostFlopGame,
}

#[pymethods]
impl PostFlopGame {
    #[new]
    fn new(card_config: &mut CardConfig, action_tree: &mut ActionTree) -> PyResult<Self> {
        let cc = card_config
            .inner
            .take()
            .ok_or_else(|| PyValueError::new_err("CardConfig has already been consumed"))?;
        let at = action_tree
            .inner
            .take()
            .ok_or_else(|| PyValueError::new_err("ActionTree has already been consumed"))?;
        let game = solver::PostFlopGame::with_config(cc, at).map_err(to_py_err)?;
        Ok(PostFlopGame { inner: game })
    }

    fn allocate_memory(&mut self, enable_compression: bool) {
        self.inner.allocate_memory(enable_compression);
    }

    #[pyo3(signature = (max_iterations = 1000, target_exploitability = 0.5, print_progress = false))]
    fn solve(
        &mut self,
        max_iterations: u32,
        target_exploitability: f32,
        print_progress: bool,
    ) -> f32 {
        solver::solve(
            &mut self.inner,
            max_iterations,
            target_exploitability,
            print_progress,
        )
    }

    fn memory_usage(&self) -> (u64, u64) {
        self.inner.memory_usage()
    }

    fn private_cards(&self, player: usize) -> PyResult<Vec<String>> {
        let cards = self.inner.private_cards(player);
        solver::holes_to_strings(cards).map_err(to_py_err)
    }

    fn num_private_hands(&self, player: usize) -> usize {
        self.inner.private_cards(player).len()
    }

    fn back_to_root(&mut self) {
        self.inner.back_to_root();
    }

    fn history(&self) -> Vec<usize> {
        self.inner.history().to_vec()
    }

    fn apply_history(&mut self, history: Vec<usize>) {
        self.inner.apply_history(&history);
    }

    fn is_terminal_node(&self) -> bool {
        self.inner.is_terminal_node()
    }

    fn is_chance_node(&self) -> bool {
        self.inner.is_chance_node()
    }

    fn available_actions<'py>(&self, py: Python<'py>) -> Vec<Py<PyAny>> {
        self.inner
            .available_actions()
            .into_iter()
            .map(|a| action_to_py(py, a))
            .collect()
    }

    fn possible_cards(&self) -> Vec<String> {
        let mask = self.inner.possible_cards();
        let mut cards = Vec::new();
        for i in 0..52u8 {
            if mask & (1u64 << i) != 0 {
                if let Ok(s) = solver::card_to_string(i) {
                    cards.push(s);
                }
            }
        }
        cards
    }

    fn current_player(&self) -> usize {
        self.inner.current_player()
    }

    fn current_board(&self) -> PyResult<Vec<String>> {
        self.inner
            .current_board()
            .iter()
            .map(|&c| solver::card_to_string(c).map_err(to_py_err))
            .collect()
    }

    fn play(&mut self, action: usize) {
        self.inner.play(action);
    }

    fn play_card(&mut self, card: &str) -> PyResult<()> {
        let c = solver::card_from_str(card).map_err(to_py_err)?;
        self.inner.play(c as usize);
        Ok(())
    }

    fn cache_normalized_weights(&mut self) {
        self.inner.cache_normalized_weights();
    }

    fn weights(&self, player: usize) -> Vec<f32> {
        self.inner.weights(player).to_vec()
    }

    fn normalized_weights(&self, player: usize) -> Vec<f32> {
        self.inner.normalized_weights(player).to_vec()
    }

    fn equity(&self, player: usize) -> Vec<f32> {
        self.inner.equity(player)
    }

    fn expected_values(&self, player: usize) -> Vec<f32> {
        self.inner.expected_values(player)
    }

    fn expected_values_detail(&self, player: usize) -> Vec<f32> {
        self.inner.expected_values_detail(player)
    }

    fn strategy(&self) -> Vec<f32> {
        self.inner.strategy()
    }

    fn total_bet_amount(&self) -> [i32; 2] {
        self.inner.total_bet_amount()
    }

    fn exploitability(&self) -> f32 {
        solver::compute_exploitability(&self.inner)
    }

    fn ev(&self) -> [f32; 2] {
        solver::compute_current_ev(&self.inner)
    }

    fn lock_current_strategy(&mut self, strategy: Vec<f32>) {
        self.inner.lock_current_strategy(&strategy);
    }

    fn unlock_current_strategy(&mut self) {
        self.inner.unlock_current_strategy();
    }

    fn current_locking_strategy(&self) -> Option<Vec<f32>> {
        self.inner.current_locking_strategy()
    }

    fn to_bytes<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let mut buf = Vec::new();
        solver::save_data_into_std_write(&self.inner, "", &mut buf, None).map_err(to_py_err)?;
        Ok(PyBytes::new(py, &buf))
    }

    #[staticmethod]
    fn from_bytes(data: &[u8]) -> PyResult<Self> {
        let mut cursor = std::io::Cursor::new(data);
        let (game, _memo): (solver::PostFlopGame, String) =
            solver::load_data_from_std_read(&mut cursor, None).map_err(to_py_err)?;
        Ok(PostFlopGame { inner: game })
    }
}

/// Python bindings for the postflop-solver library.
#[pymodule]
fn postflop_solver(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Range>()?;
    m.add_class::<BetSizeOptions>()?;
    m.add_class::<DonkSizeOptions>()?;
    m.add_class::<TreeConfig>()?;
    m.add_class::<CardConfig>()?;
    m.add_class::<ActionTree>()?;
    m.add_class::<PostFlopGame>()?;
    Ok(())
}
