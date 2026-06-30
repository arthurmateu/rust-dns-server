struct _Message {
    header: Header,
    question: u8,
    answer: u8,
    authority: u8,
    additional: u8,
}

pub struct Header {
    pub packet_identifier: u16, // ID | 16bits, random ID assigned to query packets. Response packets must reply with same ID
    pub query_response_indicator: bool, // QR | 1 bit, 1 for reply and 0 for question
    pub operation_code: u16,    // OPCODE | 4 bits, specifies the kind of query in a message
    pub authoritative_answer: bool, // AA | 1 bit if the responding server owns the domain queried
    pub truncation: bool,       // TC | 1 if the message is larger than 512 bytes
    pub recursion_desired: bool, // RD | Sender sets to 1 if query should be recursively resolved
    pub recursion_available: bool, // RA | Server sends 1 if available
    pub reserved: u16,          // Z | 3 bits, used by DNSSEC queries
    pub response_code: u16,     // RCODE | 4 bits, status of the response
    pub question_count: u16,    // QDCOUNT | 16 bits
    pub answer_record_count: u16, // ANCOUNT | 16 bits
    pub authority_record_count: u16, // NSCOUNT | 16 bits
    pub additional_record_count: u16, // ARCOUNT | 16 bits
}

impl Header {
    pub fn into_bytes(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(12);

        bytes.extend_from_slice(&self.packet_identifier.to_be_bytes());

        let flags = ((self.query_response_indicator as u16) << 15)
            | ((self.operation_code) << 11)
            | ((self.authoritative_answer as u16) << 10)
            | ((self.truncation as u16) << 9)
            | ((self.recursion_desired as u16) << 8)
            | ((self.recursion_available as u16) << 7)
            | ((self.reserved) << 4);
        bytes.extend_from_slice(&flags.to_be_bytes());

        bytes.extend_from_slice(&self.response_code.to_be_bytes());
        bytes.extend_from_slice(&self.question_count.to_be_bytes());
        bytes.extend_from_slice(&self.answer_record_count.to_be_bytes());
        bytes.extend_from_slice(&self.authority_record_count.to_be_bytes());
        bytes.extend_from_slice(&self.additional_record_count.to_be_bytes());

        bytes
    }
}
