use codecrafters_dns_server::{Answer, Header, Message, Question};
use std::net::UdpSocket;

fn main() {
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);

                udp_socket
                    .send_to(&get_message().to_bytes(), source)
                    .expect("Failed to send response");
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}

fn get_message() -> Message {
    let header = Header {
        packet_identifier: 1234,
        query_response_indicator: true,
        operation_code: 0,
        authoritative_answer: false,
        truncation: false,
        recursion_desired: false,
        recursion_available: false,
        reserved: 0,
        response_code: 0,
        question_count: 1,
        answer_record_count: 1,
        authority_record_count: 0,
        additional_record_count: 0,
    };

    let question = Question {
        domain_name: Vec::from("\x0ccodecrafters\x02io\0".as_bytes()),
        record_type: 1,
        class: 1,
    };

    let answer = Answer {
        domain_name: Vec::from("\x0ccodecrafters\x02io\0".as_bytes()),
        record_type: 1,
        class: 1,
        ttl: 60,
        record_length: 4,
        record_data: Vec::from("\x08\x08\x08\x08\0".as_bytes()),
    };

    Message {
        header: header,
        question: question,
        answer: answer,
    }
}
