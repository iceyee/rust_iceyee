// **************************************************
// *  Author: Iceyee                                *
// *  Mail: iceyee.studio@qq.com                    *
// *  Git: https://github.com/iceyee                *
// **************************************************
//

//! HTTP协议.

pub mod client;
pub mod server;

use iceyee_encoder::UrlEncoder;
use iceyee_error::CString;
use std::collections::BTreeMap;
use std::time::Duration;
use tokio::io::AsyncRead;
use tokio::io::AsyncReadExt;

/* Use. */

/* Enum. */

/// 常用的状态码.
///
/// - 200 OK
/// - 201 Created
/// - 202 Accepted
/// - 204 No Content
/// - 301 Moved Permanently
/// - 302 Moved Temporarily
/// - 304 Not Modified
/// - 400 Bad Request
/// - 401 Unauthorized
/// - 403 Forbidden
/// - 404 Not Found
/// - 500 Internal Server Error
/// - 501 Not Implemented
/// - 502 Bad Gateway
/// - 503 Service Unavailable
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    OK(Option<String>),
    Created(String),
    Accepted(Option<String>),
    NoContent,
    MovedPermanently(String),
    MovedTemporarily(String),
    NotModified(Option<String>),
    BadRequest(Option<String>),
    Unauthorized(Option<String>),
    Forbidden(Option<String>),
    NotFound(Option<String>),
    InternalServerError(Option<String>),
    NotImplemented(Option<String>),
    BadGateway(Option<String>),
    ServiceUnavailable(Option<String>),
    UnknownStatusCode,
}

impl From<u16> for Status {
    fn from(value: u16) -> Self {
        match value {
            200 => Self::OK(None),
            201 => Self::Created("".to_string()),
            202 => Self::Accepted(None),
            204 => Self::NoContent,
            301 => Self::MovedPermanently("".to_string()),
            302 => Self::MovedTemporarily("".to_string()),
            304 => Self::NotModified(None),
            400 => Self::BadRequest(None),
            401 => Self::Unauthorized(None),
            403 => Self::Forbidden(None),
            404 => Self::NotFound(None),
            500 => Self::InternalServerError(None),
            501 => Self::NotImplemented(None),
            502 => Self::BadGateway(None),
            503 => Self::ServiceUnavailable(None),
            _ => Self::UnknownStatusCode,
        }
    }
}

impl From<Status> for u16 {
    fn from(value: Status) -> u16 {
        return match value {
            Status::OK(_) => 200,
            Status::Created(_) => 201,
            Status::Accepted(_) => 202,
            Status::NoContent => 204,
            Status::MovedPermanently(_) => 301,
            Status::MovedTemporarily(_) => 302,
            Status::NotModified(_) => 304,
            Status::BadRequest(_) => 400,
            Status::Unauthorized(_) => 401,
            Status::Forbidden(_) => 403,
            Status::NotFound(_) => 404,
            Status::InternalServerError(_) => 500,
            Status::NotImplemented(_) => 501,
            Status::BadGateway(_) => 502,
            Status::ServiceUnavailable(_) => 503,
            Status::UnknownStatusCode => 0,
        };
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let default_string: String = self.default_string();
        return match self {
            Self::OK(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::Created(s) => f.write_str(s),
            Self::Accepted(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::NoContent => f.write_str(""),
            Self::NotModified(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::BadRequest(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::Unauthorized(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::Forbidden(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::NotFound(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::InternalServerError(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::NotImplemented(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::BadGateway(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::ServiceUnavailable(s) => f.write_str(s.as_deref().unwrap_or(&default_string)),
            Self::MovedPermanently(s) => f.write_str(s),
            Self::MovedTemporarily(s) => f.write_str(s),
            Self::UnknownStatusCode => f.write_str("Unknown Status Code"),
        };
    }
}

impl Status {
    pub fn default_string(&self) -> String {
        return match self {
            Self::OK(_) => "OK".to_string(),
            Self::Created(_) => "Created".to_string(),
            Self::Accepted(_) => "Accepted".to_string(),
            Self::NoContent => "No Content".to_string(),
            Self::MovedPermanently(_) => "Moved Permanently".to_string(),
            Self::MovedTemporarily(_) => "Moved Temporarily".to_string(),
            Self::NotModified(_) => "Not Modified".to_string(),
            Self::BadRequest(_) => "Bad Request".to_string(),
            Self::Unauthorized(_) => "Unauthorized".to_string(),
            Self::Forbidden(_) => "Forbidden".to_string(),
            Self::NotFound(_) => "Not Found".to_string(),
            Self::InternalServerError(_) => "Internal Server Error".to_string(),
            Self::NotImplemented(_) => "Not Implemented".to_string(),
            Self::BadGateway(_) => "Bad Gateway".to_string(),
            Self::ServiceUnavailable(_) => "Service Unavailable".to_string(),
            Self::UnknownStatusCode => "Unknown Status Code".to_string(),
        };
    }
}

/* Trait. */

/* Struct. */

/// Url参数.
#[derive(Clone, Debug, Default)]
pub struct Args {
    hm: BTreeMap<String, Vec<String>>,
    empty_vec: Vec<String>,
}

impl std::fmt::Display for Args {
    /// 转字符串, 如'?a=1&b=2&b=3', 包含url编码.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write as _;
        let mut first: bool = true;
        for key in self.hm.keys() {
            for value in self.hm.get(key).expect("") {
                if first {
                    f.write_char('?')?;
                    first = false;
                } else {
                    f.write_char('&')?;
                }
                f.write_str(UrlEncoder::encode(key).as_str())?;
                f.write_char('=')?;
                f.write_str(UrlEncoder::encode(value).as_str())?;
            }
        }
        return Ok(());
    }
}

/// 解析参数, 例如'?a=1&a=2&b=3'解析得到\[(a,1),(a,2),(b,3)\].
///
/// 解析包括URL解码.
///
/// 没有异常.
impl std::str::FromStr for Args {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut args: Args = Args::default();
        for x in s.split(['?', '&']) {
            if !x.contains('=') {
                continue;
            }
            let mut a001 = x.splitn(2, '=');
            let key: String = a001.next().unwrap().to_string();
            let key: String = UrlEncoder::decode(&key).unwrap_or_else(|_| "".to_string());
            let value: String = a001.next().unwrap().to_string();
            let value: String = UrlEncoder::decode(&value).unwrap_or_else(|_| "".to_string());
            if !args.hm.contains_key(&key) {
                args.hm.insert(key.clone(), Vec::new());
            }
            args.hm.get_mut(&key).expect("NEVER").push(value);
        }
        return Ok(args);
    }
}

impl Args {
    pub fn add(&mut self, key: &str, value: &str) {
        if !self.hm.contains_key(key) {
            self.hm.insert(key.to_string(), Vec::new());
        }
        self.hm.get_mut(key).expect("NEVER").push(value.to_string());
        return;
    }

    pub fn remove(&mut self, key: &str) {
        self.hm.remove(key);
        return;
    }

    pub fn get<'a>(&'a self, key: &str) -> &'a Vec<String> {
        return self.hm.get(key).unwrap_or_else(|| &self.empty_vec);
    }
}

#[derive(Clone, Debug)]
enum State {
    Protocol,
    Host,
    Port,
    Path,
    Query,
    Fragment,
}

/// 统一资源定位器, Uniform Resource Locator.
///
/// http_URL = "http:" "//" host \[ ":" port \] \[ abs_path \]
#[derive(Clone, Debug)]
pub struct Url {
    pub protocol: String,
    pub host: String,
    pub port: u16,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

impl std::default::Default for Url {
    fn default() -> Self {
        return Url {
            protocol: "http:".to_string(),
            host: "localhost".to_string(),
            port: 80,
            path: "/".to_string(),
            query: None,
            fragment: None,
        };
    }
}

impl std::str::FromStr for Url {
    type Err = CString;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let link: String = s.to_string();
        let value: &[u8] = s.as_bytes();
        let length: usize = value.len();
        let mut state: State = State::Protocol;
        let mut index: usize = 0;
        let mut buffer: Vec<u8> = Vec::new();
        let mut url: Url = Url::default();
        url.port = 0;
        while index < length {
            match state {
                State::Protocol => {
                    if value[index] == b'/' {
                        /* 协议后必须紧跟两个斜杠, 且不能把斜杠后的首字符跳过. */
                        if length <= index + 1 || value[index + 1] != b'/' {
                            return Err(iceyee_error::c!(link));
                        }
                        let protocol: String = String::from_utf8(buffer.to_vec())
                            .map_err(|e| iceyee_error::c!(e, link))?;
                        if !protocol.ends_with(":") {
                            return Err(iceyee_error::c!(link));
                        }
                        url.protocol = protocol;
                        buffer.clear();
                        state = State::Host;
                        index += 2;
                    } else {
                        buffer.push(value[index]);
                        index += 1;
                    }
                }
                State::Host => match value[index] {
                    b':' | b'/' | b'?' | b'#' => {
                        let host: String = String::from_utf8(buffer.to_vec())
                            .map_err(|e| iceyee_error::c!(e, link))?;
                        if host.len() == 0 {
                            return Err(iceyee_error::c!(link));
                        }
                        url.host = host;
                        buffer.clear();
                        match value[index] {
                            b':' => {
                                state = State::Port;
                                index += 1;
                            }
                            b'/' => {
                                state = State::Path;
                                index += 0;
                            }
                            b'?' => {
                                state = State::Query;
                                index += 0;
                            }
                            b'#' => {
                                state = State::Fragment;
                                index += 0;
                            }
                            _ => {
                                panic!("NEVER");
                            }
                        }
                    }
                    c => {
                        buffer.push(c);
                        index += 1;
                    }
                },
                State::Port => match value[index] {
                    b'/' | b'?' | b'#' => {
                        let port: u16 = String::from_utf8(buffer.to_vec())
                            .map_err(|e| iceyee_error::c!(e, link))?
                            .parse::<u16>()
                            .map_err(|e| iceyee_error::c!(e, link))?;
                        if port == 0 {
                            return Err(iceyee_error::c!(link));
                        }
                        url.port = port;
                        buffer.clear();
                        match value[index] {
                            b'/' => {
                                state = State::Path;
                                index += 0;
                            }
                            b'?' => {
                                state = State::Query;
                                index += 0;
                            }
                            b'#' => {
                                state = State::Fragment;
                                index += 0;
                            }
                            _ => {
                                panic!("NEVER");
                            }
                        }
                    }
                    c => {
                        buffer.push(c);
                        index += 1;
                    }
                },
                State::Path => match value[index] {
                    b'?' | b'#' => {
                        let path: String = String::from_utf8(buffer.to_vec())
                            .map_err(|e| iceyee_error::c!(e, link))?;
                        url.path = path;
                        buffer.clear();
                        match value[index] {
                            b'?' => {
                                state = State::Query;
                                index += 0;
                            }
                            b'#' => {
                                state = State::Fragment;
                                index += 0;
                            }
                            _ => {
                                panic!("NEVER");
                            }
                        }
                    }
                    c => {
                        buffer.push(c);
                        index += 1;
                    }
                },
                State::Query => match value[index] {
                    b'#' => {
                        let query: String = String::from_utf8(buffer.to_vec())
                            .map_err(|e| iceyee_error::c!(e, link))?;
                        url.query = Some(query);
                        buffer.clear();
                        state = State::Fragment;
                        index += 0;
                    }
                    c => {
                        buffer.push(c);
                        index += 1;
                    }
                },
                State::Fragment => {
                    buffer.push(value[index]);
                    index += 1;
                }
            }
        } // while index < length
        match state {
            State::Protocol => {
                return Err(iceyee_error::c!(link));
            }
            State::Host => {
                let host: String =
                    String::from_utf8(buffer.to_vec()).map_err(|e| iceyee_error::c!(e, link))?;
                if host.len() == 0 {
                    return Err(iceyee_error::c!(link));
                }
                url.host = host;
            }
            State::Port => {
                let port: u16 = String::from_utf8(buffer.to_vec())
                    .map_err(|e| iceyee_error::c!(e, link))?
                    .parse::<u16>()
                    .map_err(|e| iceyee_error::c!(e, link))?;
                if port == 0 {
                    return Err(iceyee_error::c!(link));
                }
                url.port = port;
            }
            State::Path => {
                let path: String =
                    String::from_utf8(buffer.to_vec()).map_err(|e| iceyee_error::c!(e, link))?;
                url.path = path;
            }
            State::Query => {
                let query: String =
                    String::from_utf8(buffer.to_vec()).map_err(|e| iceyee_error::c!(e, link))?;
                url.query = Some(query);
            }
            State::Fragment => {
                let fragment: String =
                    String::from_utf8(buffer.to_vec()).map_err(|e| iceyee_error::c!(e, link))?;
                url.fragment = Some(fragment);
            }
        }
        if url.protocol == "https:" && url.port == 0 {
            url.port = 443;
        }
        if url.port == 0 {
            url.port = 80;
        }
        if url.path.len() == 0 {
            url.path = "/".to_string();
        }
        return Ok(url);
    }
}

#[derive(Clone, Debug)]
struct Buffer {
    pub block: [u8; 0xFFFF],
    pub length: usize,
}

impl Buffer {
    pub fn new() -> Buffer {
        return Buffer {
            block: [0; 0xFFFF],
            length: 0,
        };
    }

    pub fn extend(&mut self, target: &[u8], length: usize) {
        if 0xFFFF < self.length + length {
            return;
        }
        for x in 0..length {
            self.block[self.length + x] = target[x];
        }
        self.length += length;
        return;
    }

    pub fn roll(&mut self, offset: usize) {
        if self.length < offset {
            self.length = 0;
            return;
        }
        for x in 0..(self.length - offset) {
            self.block[x] = self.block[offset + x];
        }
        self.length -= offset;
        return;
    }
}

/// 请求.
///
/// GET / HTTP/1.1 \r\n
///
/// Header1: Value1 \r\n
///
/// Header2: Value1 \r\n
///
/// Header3: Value1 \r\n
///
/// \r\n
///
/// \[body\]
#[derive(Clone, Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub query: Args,
    pub fragment: Option<String>,
    pub version: String,
    pub header: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl std::default::Default for Request {
    fn default() -> Self {
        return Request {
            method: "GET".to_string(),
            path: "/".to_string(),
            query: Args::default(),
            fragment: None,
            version: "HTTP/1.1".to_string(),
            header: BTreeMap::new(),
            body: Vec::new(),
        };
    }
}

/// 转成报文, 但不包含请求正文.
impl std::fmt::Display for Request {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write as _;
        f.write_str(&self.method)?;
        f.write_char(' ')?;
        f.write_str(&self.path)?;
        write!(f, "{}", &self.query)?;
        if let Some(t) = self.fragment.as_ref() {
            f.write_str(t)?;
        }
        f.write_char(' ')?;
        f.write_str(&self.version)?;
        f.write_str("\r\n")?;
        for key in self.header.keys() {
            write!(f, "{}: {}\r\n", key, self.header.get(key).unwrap())?;
        }
        f.write_str("\r\n")?;
        return Ok(());
    }
}

impl Request {
    /// 转成报文, 包含请求正文.
    pub fn to_string_with_body(&self) -> String {
        let mut output: String = self.to_string();
        match String::from_utf8(self.body.clone()) {
            Ok(s) => output.push_str(&s),
            Err(_) => output.push_str(
                format!("[body is not utf-8, and has {} bytes.]", self.body.len()).as_str(),
            ),
        }
        return output;
    }

    /// 解析数据.
    ///
    /// - @param timeout 超时, 可选, 默认1分钟.
    pub async fn read_from<R>(mut input: R, timeout: Option<u64>) -> Result<Request, CString>
    where
        R: AsyncRead + Unpin,
    {
        enum State {
            MethodSpace,
            Method,
            PathSpace,
            Path,
            VersionSpace,
            Version,
            Header,
            BodySpace,
            Body,
        }
        let mut request: Request = Request::default();
        let mut state: State = State::MethodSpace;
        let mut buffer: Buffer = Buffer::new();
        let mut bytes: Vec<u8> = Vec::new();
        let mut needed: usize = 1;
        let timeout: u64 = timeout.unwrap_or(60_000);
        'A: while 0 < needed {
            while needed <= 0xFFF && buffer.length < needed
                || 0xFFF <= needed && buffer.length < 0xFFF
            {
                let mut buf: [u8; 0xFFF] = [0; 0xFFF];
                let length: usize = match tokio::time::timeout(
                    Duration::from_millis(timeout),
                    input.read(&mut buf),
                )
                .await
                {
                    Ok(length) => length.map_err(|e| iceyee_error::c!(e))?,
                    Err(_) => return Err(iceyee_error::c!("TimedOut")),
                };
                if length == 0 {
                    return Err(iceyee_error::c!("UnexpectedEof"));
                }
                buffer.extend(&buf, length);
            }
            let mut x: usize = 0;
            match state {
                State::MethodSpace | State::PathSpace | State::VersionSpace => {
                    while x < buffer.length {
                        if !buffer.block[x].is_ascii_whitespace() {
                            match state {
                                State::MethodSpace => {
                                    state = State::Method;
                                    break;
                                }
                                State::PathSpace => {
                                    state = State::Path;
                                    break;
                                }
                                State::VersionSpace => {
                                    state = State::Version;
                                    break;
                                }
                                _ => {
                                    panic!("NEVER");
                                }
                            }
                        } else {
                            x += 1;
                        }
                    }
                }
                State::Method => {
                    while x < buffer.length {
                        if buffer.block[x].is_ascii_whitespace() {
                            request.method = String::from_utf8(bytes.clone())
                                .map_err(|e| iceyee_error::c!(e))?;
                            bytes.clear();
                            state = State::PathSpace;
                            break;
                        } else {
                            bytes.push(buffer.block[x]);
                            x += 1;
                            if 0xFF < bytes.len() {
                                return Err(iceyee_error::c!("大小非预期"));
                            }
                        }
                    }
                }
                State::Path => {
                    while x < buffer.length {
                        if buffer.block[x].is_ascii_whitespace() {
                            request.path = String::from_utf8(bytes.clone())
                                .map_err(|e| iceyee_error::c!(e))?;
                            bytes.clear();
                            state = State::VersionSpace;
                            if request.path.contains("?") {
                                let mut a001 = request.path.splitn(2, '?');
                                let a002: String = a001.next().unwrap().to_string();
                                let a003: String = a001.next().unwrap().to_string();
                                request.path = a002;
                                request.query = a003.parse::<Args>().expect("NEVER");
                            }
                            break;
                        } else {
                            bytes.push(buffer.block[x]);
                            x += 1;
                            if 0xFFF < bytes.len() {
                                return Err(iceyee_error::c!("大小非预期"));
                            }
                        }
                    }
                }
                State::Version => {
                    while x < buffer.length {
                        if buffer.block[x].is_ascii_whitespace() {
                            request.version = String::from_utf8(bytes.clone())
                                .map_err(|e| iceyee_error::c!(e))?;
                            bytes.clear();
                            state = State::Header;
                            needed = 4;
                            break;
                        } else {
                            bytes.push(buffer.block[x]);
                            x += 1;
                            if 0xFF < bytes.len() {
                                return Err(iceyee_error::c!("大小非预期"));
                            }
                        }
                    }
                }
                State::Header => {
                    while x + 3 < buffer.length {
                        if buffer.block[x + 0] == b'\r'
                            && buffer.block[x + 1] == b'\n'
                            && buffer.block[x + 2] == b'\r'
                            && buffer.block[x + 3] == b'\n'
                        {
                            let header: String = String::from_utf8(bytes.clone())
                                .map_err(|e| iceyee_error::c!(e))?;
                            bytes.clear();
                            state = State::BodySpace;
                            for line in header.split("\r\n") {
                                if line.contains(":") {
                                    let mut a001 = line.splitn(2, ':');
                                    let key: String = a001.next().unwrap().trim().to_string();
                                    let value: String = a001.next().unwrap().trim().to_string();
                                    request.header.insert(key, value);
                                }
                            }
                            break;
                        } else {
                            bytes.push(buffer.block[x]);
                            x += 1;
                            if 0xFFFF < bytes.len() {
                                return Err(iceyee_error::c!("大小非预期"));
                            }
                        }
                    }
                }
                State::BodySpace => {
                    state = State::Body;
                    x += 4;
                    let _ = x;
                    needed = if !request.header.contains_key("Content-Length") {
                        0
                    } else {
                        request
                            .header
                            .get("Content-Length")
                            .unwrap()
                            .trim()
                            .parse::<usize>()
                            .map_err(|e| iceyee_error::c!(e))?
                    };
                    if 0x3FFFFFFF < needed {
                        return Err(iceyee_error::c!("大小非预期"));
                    }
                }
                State::Body => {
                    if needed <= buffer.length {
                        for x in 0..needed {
                            bytes.push(buffer.block[x]);
                        }
                        request.body = bytes.clone();
                        bytes.clear();
                        buffer.roll(needed);
                        // needed = 0;
                        break 'A;
                    } else {
                        for x in 0..buffer.length {
                            bytes.push(buffer.block[x]);
                        }
                        needed -= buffer.length;
                        buffer.roll(buffer.length);
                    }
                }
            }
            buffer.roll(x);
        }
        return Ok(request);
    }
}

/// 响应.
///
/// HTTP/1.1 200 OK \r\n
///
/// Header1: Value1 \r\n
///
/// Header2: Value1 \r\n
///
/// Header3: Value1 \r\n
///
/// ...
///
/// \r\n
///
/// \[body\]
#[derive(Clone, Debug)]
pub struct Response {
    pub version: String,
    pub status_code: u16,
    pub status: String,
    pub header: BTreeMap<String, Vec<String>>,
    pub body: Vec<u8>,
}

impl std::default::Default for Response {
    fn default() -> Self {
        return Response {
            version: "HTTP/1.1".to_string(),
            status_code: 200,
            status: "OK".to_string(),
            header: BTreeMap::new(),
            body: Vec::new(),
        };
    }
}

impl std::fmt::Display for Response {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {}\r\n",
            self.version, self.status_code, self.status
        )?;
        for key in self.header.keys() {
            for value in self.header.get(key).unwrap() {
                write!(f, "{}: {}\r\n", key, value)?;
            }
        }
        f.write_str("\r\n")?;
        return Ok(());
    }
}

impl Response {
    /// 转成报文, 包含请求正文.
    pub fn to_string_with_body(&self) -> String {
        let mut output: String = self.to_string();
        match String::from_utf8(self.body.clone()) {
            Ok(s) => output.push_str(&s),
            Err(_) => output.push_str(
                format!("[body is not utf-8, and has {} bytes.]", self.body.len()).as_str(),
            ),
        }
        return output;
    }

    /// 解析数据.
    ///
    /// - @param timeout 超时, 可选, 默认1分钟.
    pub async fn read_from<R>(mut input: R, timeout: Option<u64>) -> Result<Response, CString>
    where
        R: AsyncRead + Unpin,
    {
        enum State {
            VersionSpace,
            Version,
            StatusCodeSpace,
            StatusCode,
            StatusSpace,
            Status,
            Header,
            BodySpace,
            Body,
            ChunkSize,
            ChunkData,
            ChunkSpace,
            ChunkEnd,
        }
        let mut response: Response = Response::default();
        let mut state: State = State::VersionSpace;
        let mut buffer: Buffer = Buffer::new();
        let mut bytes: Vec<u8> = Vec::new();
        let mut needed: usize = 1;
        let timeout: u64 = timeout.unwrap_or(60_000);
        'A: loop {
            while needed <= 0xFFF && buffer.length < needed
                || 0xFFF <= needed && buffer.length < 0xFFF
            {
                let mut buf: [u8; 0xFFF] = [0; 0xFFF];
                let length: usize = match tokio::time::timeout(
                    Duration::from_millis(timeout),
                    input.read(&mut buf),
                )
                .await
                {
                    Ok(length) => length.map_err(|e| iceyee_error::c!(e))?,
                    Err(_) => return Err(iceyee_error::c!("TimedOut")),
                };
                if length == 0 {
                    return Err(iceyee_error::c!("UnexpectedEof"));
                }
                buffer.extend(&buf, length);
            }
            let mut x: usize = 0;
            match state {
                State::VersionSpace => {
                    while x < buffer.length {
                        if buffer.block[x].is_ascii_whitespace() {
                            x += 1;
                        } else {
                            state = State::Version;
                            break;
                        }
                    }
                }
                State::Version => {
                    while x < buffer.length {
                        if buffer.block[x].is_ascii_whitespace() {
                            response.version = String::from_utf8(bytes.clone())
                                .map_err(|e| iceyee_error::c!(e))?;
                            bytes.clear();
                            state = State::StatusCodeSpace;
                            break;
                        } else {
                            bytes.push(buffer.block[x]);
                            x += 1;
                        }
                    }
                }
                State::StatusCodeSpace => {
                    while x < buffer.length {
                        if buffer.block[x].is_ascii_whitespace() {
                            x += 1;
                        } else {
                            state = State::StatusCode;
                            break;
                        }
                    }
                }
                State::StatusCode => {
                    while x < buffer.length {
                        if buffer.block[x].is_ascii_whitespace() {
                            response.status_code = String::from_utf8(bytes.clone())
                                .map_err(|e| iceyee_error::c!(e))?
                                .parse::<u16>()
                                .map_err(|e| iceyee_error::c!(e))?;
                            bytes.clear();
                            state = State::StatusSpace;
                            needed = 2;
                            break;
                        } else {
                            bytes.push(buffer.block[x]);
                            x += 1;
                        }
                    }
                }
                State::StatusSpace => {
                    while x + 1 < buffer.length {
                        if !buffer.block[x].is_ascii_whitespace() {
                            state = State::Status;
                            break;
                        } else if buffer.block[x] == b'\r' && buffer.block[x + 1] == b'\n' {
                            response.status = "".to_string();
                            state = State::Header;
                            needed = 4;
                            break;
                        } else {
                            x += 1;
                        }
                    }
                }
                State::Status => {
                    while x + 1 < buffer.length {
                        if buffer.block[x] == b'\r' && buffer.block[x + 1] == b'\n' {
                            response.status = String::from_utf8(bytes.clone())
                                .map_err(|e| iceyee_error::c!(e))?;
                            bytes.clear();
                            state = State::Header;
                            needed = 4;
                            break;
                        } else {
                            bytes.push(buffer.block[x]);
                            x += 1;
                        }
                    }
                }
                State::Header => {
                    while x + 3 < buffer.length {
                        if buffer.block[x + 0] == b'\r'
                            && buffer.block[x + 1] == b'\n'
                            && buffer.block[x + 2] == b'\r'
                            && buffer.block[x + 3] == b'\n'
                        {
                            let a001: String = String::from_utf8(bytes.clone())
                                .map_err(|e| iceyee_error::c!(e))?;
                            bytes.clear();
                            for line in a001.split("\r\n") {
                                if line.contains(":") {
                                    let mut a002 = line.splitn(2, ":");
                                    let key: String = a002.next().unwrap().trim().to_string();
                                    let value: String = a002.next().unwrap().trim().to_string();
                                    if !response.header.contains_key(&key) {
                                        response.header.insert(key.clone(), Vec::new());
                                    }
                                    response.header.get_mut(&key).unwrap().push(value);
                                }
                            }
                            state = State::BodySpace;
                            break;
                        } else {
                            bytes.push(buffer.block[x]);
                            x += 1;
                        }
                    }
                }
                State::BodySpace => {
                    x += 4;
                    if response.header.contains_key("Content-Length") {
                        needed = response.header.get("Content-Length").unwrap().as_slice()[0]
                            .parse::<usize>()
                            .map_err(|e| iceyee_error::c!(e))?;
                        state = State::Body;
                    } else if response.header.contains_key("Transfer-Encoding") {
                        needed = 2;
                        state = State::ChunkSize;
                    } else {
                        needed = 0;
                        state = State::Body;
                    }
                }
                State::Body => {
                    if needed <= buffer.length {
                        for x in 0..needed {
                            response.body.push(buffer.block[x]);
                        }
                        buffer.roll(needed);
                        needed = 0;
                        _ = needed;
                        break 'A;
                    } else {
                        for x in 0..buffer.length {
                            response.body.push(buffer.block[x]);
                        }
                        needed -= buffer.length;
                        buffer.roll(buffer.length);
                    }
                }
                State::ChunkSize => {
                    while x + 1 < buffer.length {
                        if buffer.block[x] == b'\r' && buffer.block[x + 1] == b'\n' {
                            let a001: String = String::from_utf8(bytes.clone())
                                .map_err(|e| iceyee_error::c!(e))?;
                            needed = usize::from_str_radix(&a001, 16)
                                .map_err(|e| iceyee_error::c!(e))?;
                            bytes.clear();
                            if needed == 0 {
                                needed = 2;
                                x += 2;
                                state = State::ChunkEnd;
                            } else {
                                x += 2;
                                state = State::ChunkData;
                            }
                            break;
                        } else {
                            bytes.push(buffer.block[x]);
                            x += 1;
                        }
                    }
                }
                State::ChunkData => {
                    if needed <= buffer.length {
                        for x in 0..needed {
                            response.body.push(buffer.block[x]);
                        }
                        buffer.roll(needed);
                        needed = 2;
                        state = State::ChunkSpace;
                    } else {
                        for x in 0..buffer.length {
                            response.body.push(buffer.block[x]);
                        }
                        needed -= buffer.length;
                        buffer.roll(buffer.length);
                    }
                }
                State::ChunkSpace => {
                    if buffer.block[0] != b'\r' || buffer.block[1] != b'\n' {
                        return Err(iceyee_error::c!("非预期的格式"));
                    }
                    bytes.clear();
                    x += 2;
                    needed = 2;
                    state = State::ChunkSize;
                }
                State::ChunkEnd => {
                    if buffer.block[0] != b'\r' || buffer.block[1] != b'\n' {
                        return Err(iceyee_error::c!("非预期的格式"));
                    }
                    buffer.roll(2);
                    break 'A;
                }
            } // match state{}
            buffer.roll(x);
        }
        return Ok(response);
    }
}

/* Function. */
