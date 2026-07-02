pub struct Message {
    pub header: Header,
    pub question: Question,
    // answer: u16,
    // authority: u16,
    // additional: u16,
}

impl Message {
    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = Vec::new();

        bytes.extend_from_slice(&self.header.to_bytes());
        println!("{:?}", bytes);
        bytes.extend_from_slice(&self.question.to_bytes());
        println!("{:?}", bytes);
        bytes
    }
}

pub struct Header {
    pub packet_identifier: u16,
    pub query_response_indicator: bool,
    pub operation_code: u16,
    pub authoritative_answer: bool,
    pub truncation: bool,
    pub recursion_desired: bool,
    pub recursion_available: bool,
    pub reserved: u16,
    pub response_code: u16,
    pub question_count: u16, // should eventually be dynamic
    pub answer_record_count: u16,
    pub authority_record_count: u16,
    pub additional_record_count: u16,
}

impl Header {
    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(12);

        bytes.extend_from_slice(&self.packet_identifier.to_be_bytes());

        let flags = ((self.query_response_indicator as u16) << 15)
            | ((self.operation_code) << 11)
            | ((self.authoritative_answer as u16) << 10)
            | ((self.truncation as u16) << 9)
            | ((self.recursion_desired as u16) << 8)
            | ((self.recursion_available as u16) << 7)
            | ((self.reserved) << 4)
            | (self.response_code);
        bytes.extend_from_slice(&flags.to_be_bytes());

        bytes.extend_from_slice(&self.question_count.to_be_bytes());
        bytes.extend_from_slice(&self.answer_record_count.to_be_bytes());
        bytes.extend_from_slice(&self.authority_record_count.to_be_bytes());
        bytes.extend_from_slice(&self.additional_record_count.to_be_bytes());

        bytes
    }

    fn _get_question_count(self, _question: Question) -> u16 {
        todo!()
    }
}

// https://www.rfc-editor.org/rfc/rfc1035#section-4.1.2
pub struct Question {
    pub domain_name: Vec<u8>, // should eventually be dynamic from string -> encoded
    pub record_type: u16,     // https://www.rfc-editor.org/rfc/rfc1035#section-3.2.2
    pub class: u16,           // https://www.rfc-editor.org/info/rfc1035/#section-3.2.4
}

impl Question {
    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = Vec::new();

        bytes.extend_from_slice(&self.domain_name);
        bytes.extend_from_slice(&self.record_type.to_be_bytes());
        bytes.extend_from_slice(&self.class.to_be_bytes());
        bytes
    }

    fn _encode_domain_name() -> Vec<u8> {
        todo!()
    }
}
