// Define the structures and enum as per the architecture requirements

// HybridState structure
#[derive(Debug, Clone)]
pub struct HybridState {
    pub state_data: String,
    pub timestamp: u64,
}

// ZKProofMetadata structure
#[derive(Debug, Clone)]
pub struct ZKProofMetadata {
    pub proof_id: String,
    pub created_at: u64,
}

// PlayerProfile structure
#[derive(Debug, Clone)]
pub struct PlayerProfile {
    pub player_id: String,
    pub profile_data: String,
}

// EnterpriseDataCommitment structure
#[derive(Debug, Clone)]
pub struct EnterpriseDataCommitment {
    pub commitment_id: String,
    pub data_hash: String,
}

// AuditLog structure
#[derive(Debug, Clone)]
pub struct AuditLog {
    pub log_id: String,
    pub action: String,
    pub timestamp: u64,
}

// VerificationResult structure
#[derive(Debug, Clone)]
pub struct VerificationResult {
    pub result_id: String,
    pub is_verified: bool,
}

// ProofType enum
#[derive(Debug, Clone)]
pub enum ProofType {
    Public,
    Private,
    Anonymous,
}