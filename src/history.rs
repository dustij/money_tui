use time::OffsetDateTime;

#[derive(Debug, Clone)]
pub enum MutationKind {
    AccountAdded { name: String },
    AccountDeleted { name: String },
    TransactionAdded { account: String, amount: String, date: String },
    TransactionDeleted { account: String, amount: String, date: String },
}

#[derive(Debug, Clone)]
pub struct Mutation {
    pub kind: MutationKind,
    pub timestamp: OffsetDateTime,
}

impl Mutation {
    pub fn new(kind: MutationKind) -> Self {
        Self {
            kind,
            timestamp: OffsetDateTime::now_utc(),
        }
    }

    pub fn format(&self) -> String {
        // Format time as HH:MM:SS
        let time_str = format!(
            "{:02}:{:02}:{:02}",
            self.timestamp.hour(),
            self.timestamp.minute(),
            self.timestamp.second()
        );

        match &self.kind {
            MutationKind::AccountAdded { name } => {
                format!("[{}] Added account: {}", time_str, name)
            }
            MutationKind::AccountDeleted { name } => {
                format!("[{}] Deleted account: {}", time_str, name)
            }
            MutationKind::TransactionAdded { account, amount, date } => {
                format!("[{}] Added {} to {} on {}", time_str, amount, account, date)
            }
            MutationKind::TransactionDeleted { account, amount, date } => {
                format!("[{}] Deleted {} from {} on {}", time_str, amount, account, date)
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct MutationHistory {
    mutations: Vec<Mutation>,
    max_size: usize,
}

impl MutationHistory {
    pub fn new() -> Self {
        Self {
            mutations: Vec::new(),
            max_size: 100, // Keep last 100 mutations
        }
    }

    pub fn add(&mut self, mutation: Mutation) {
        self.mutations.push(mutation);
        // Keep only the most recent mutations
        if self.mutations.len() > self.max_size {
            self.mutations.remove(0);
        }
    }

    pub fn recent(&self, count: usize) -> Vec<&Mutation> {
        self.mutations.iter().rev().take(count).collect()
    }

    pub fn all(&self) -> &[Mutation] {
        &self.mutations
    }

    pub fn len(&self) -> usize {
        self.mutations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.mutations.is_empty()
    }
}

impl Default for MutationHistory {
    fn default() -> Self {
        Self::new()
    }
}
