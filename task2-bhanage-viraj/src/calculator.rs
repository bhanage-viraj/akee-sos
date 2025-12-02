///-------------------------------------------------------------------------------
///
/// This is your calculator implementation task 
/// to practice enums, structs, and methods.
/// 
/// Complete the implementation of the Calculator struct and its methods.
/// 
/// The calculator should support basic arithmetic 
/// operations (addition, subtraction, multiplication)
/// with overflow protection and maintain a history 
/// of operations.
/// 
/// Tasks:
/// 1. Implement the OperationType enum methods
/// 2. Implement the Operation struct constructor
/// 3. Implement all Calculator methods
/// 
///-------------------------------------------------------------------------------

#[derive(Clone)]
pub enum OperationType {
    Addition,
    Subtraction,
    Multiplication,
}

impl OperationType {
    /// Return the string representation of the operation
    pub fn get_sign(&self) -> &str {
        match self {
            OperationType::Addition => "+",
            OperationType::Subtraction => "-",
            OperationType::Multiplication => "*",
        }
    }

    /// Perform the operation with overflow protection
    pub fn perform(&self, x: i64, y: i64) -> Option<i64> {
        match self {
            OperationType::Addition => x.checked_add(y),
            OperationType::Subtraction => x.checked_sub(y),
            OperationType::Multiplication => x.checked_mul(y),
        }
    }
}

#[derive(Clone)]
pub struct Operation {
    pub first_num: i64,
    pub second_num: i64,
    pub operation_type: OperationType,
}

impl Operation {
    /// Create a new Operation
    pub fn new(first_num: i64, second_num: i64, operation_type: OperationType) -> Self {
        Self {
            first_num,
            second_num,
            operation_type,
        }
    }
}

pub struct Calculator {
    pub history: Vec<Operation>,
}

impl Calculator {
    /// Create a new Calculator with empty history
    pub fn new() -> Self {
        Self { history: Vec::new() }
    }

    /// Perform addition and store in history
    pub fn addition(&mut self, x: i64, y: i64) -> Option<i64> {
        let op = Operation::new(x, y, OperationType::Addition);
        if let Some(result) = op.operation_type.perform(x, y) {
            self.history.push(op);
            Some(result)
        } else {
            None
        }
    }

    /// Perform subtraction and store in history
    pub fn subtraction(&mut self, x: i64, y: i64) -> Option<i64> {
        let op = Operation::new(x, y, OperationType::Subtraction);
        if let Some(result) = op.operation_type.perform(x, y) {
            self.history.push(op);
            Some(result)
        } else {
            None
        }
    }

    /// Perform multiplication and store in history
    pub fn multiplication(&mut self, x: i64, y: i64) -> Option<i64> {
        let op = Operation::new(x, y, OperationType::Multiplication);
        if let Some(result) = op.operation_type.perform(x, y) {
            self.history.push(op);
            Some(result)
        } else {
            None
        }
    }

    /// Generate formatted string of history
    pub fn show_history(&self) -> String {
        let mut result = String::new();
        for (i, op) in self.history.iter().enumerate() {
            if let Some(value) = op.operation_type.perform(op.first_num, op.second_num) {
                result.push_str(&format!(
                    "{}: {} {} {} = {}\n",
                    i,
                    op.first_num,
                    op.operation_type.get_sign(),
                    op.second_num,
                    value
                ));
            }
        }
        result
    }

    /// Repeat operation by index
    pub fn repeat(&mut self, operation_index: usize) -> Option<i64> {
        if let Some(op) = self.history.get(operation_index) {
            let first = op.first_num;
            let second = op.second_num;
            let op_type = op.operation_type.clone();
            if let Some(result) = op_type.perform(first, second) {
                self.history.push(Operation::new(first, second, op_type));
                Some(result)
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Clear all history
    pub fn clear_history(&mut self) {
        self.history.clear();
    }
}
