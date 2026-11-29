//! The errors the NBT writers and the reader return.

use thiserror::Error;

/// Errors raised while encoding an NBT tag tree.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum NbtIoError {
    /// A [`List`](crate::tag::List) declared one element type but an item carried another.
    #[error("nbt: list declared element type {declared} but item {index} has type {actual}")]
    HeterogeneousList {
        /// The declared element type id.
        declared: u8,
        /// The mismatching item's index.
        index: usize,
        /// The mismatching item's type id.
        actual: u8,
    },
    /// An empty [`List`](crate::tag::List) declared an element type other than `TAG_End`.
    #[error("nbt: empty list declared element type {declared}, expected 0 (TAG_End)")]
    EmptyListWithElementType {
        /// The declared element type id.
        declared: u8,
    },
    /// A string whose encoding takes more bytes than its `u16` length prefix counts.
    #[error("nbt: the string takes {len} bytes of {encoding}, past the 65535 an NBT string holds")]
    StringTooLong {
        /// The bytes the string's encoding takes.
        len: usize,
        /// `"Modified UTF-8"` (Java) or `"UTF-8"` (Bedrock).
        encoding: &'static str,
    },
    /// A list or array longer than its `i32` length prefix counts.
    #[error("nbt: {context} length {len} exceeds wire limit {limit}")]
    LengthOverflow {
        /// `"list"`, `"byte_array"`, `"int_array"` or `"long_array"`.
        context: &'static str,
        /// The length.
        len: usize,
        /// The prefix's maximum.
        limit: usize,
    },
    /// An I/O failure.
    #[error("nbt I/O: {0}")]
    Io(#[from] std::io::Error),
}

/// Why bytes could not be read as NBT. A fault in the NBT says where in the uncompressed stream it
/// starts, but for [`Self::RootNotCompound`], which is always the first byte.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum NbtReadError {
    /// The root tag is not a compound.
    #[error("nbt: the root tag has type {id}, expected 10 (TAG_Compound)")]
    RootNotCompound {
        /// The root's type id.
        id: u8,
    },
    /// A type id past `TAG_Long_Array` (12).
    #[error("nbt: tag type {id} at byte {offset} is not a value type (1 to 12)")]
    UnknownTagType {
        /// The type id.
        id: u8,
        /// Where its byte sits.
        offset: u64,
    },
    /// A list or array whose `i32` length prefix is negative.
    #[error("nbt: the {context} at byte {offset} declares the negative length {len}")]
    NegativeLength {
        /// `"list"`, `"byte_array"`, `"int_array"` or `"long_array"`.
        context: &'static str,
        /// The declared length.
        len: i32,
        /// Where the prefix starts.
        offset: u64,
    },
    /// A non-empty list that declares `TAG_End` as its element type.
    #[error("nbt: the list at byte {offset} holds {len} items of type 0 (TAG_End)")]
    ListOfEnd {
        /// The declared length.
        len: i32,
        /// Where the list's element type sits.
        offset: u64,
    },
    /// A list or array longer than the reader was told to accept.
    #[error(
        "nbt: the {context} at byte {offset} declares {len} items, past this reader's limit of \
         {limit}"
    )]
    TooLong {
        /// `"list"`, `"byte_array"`, `"int_array"` or `"long_array"`.
        context: &'static str,
        /// The declared length.
        len: usize,
        /// The most items the reader accepts.
        limit: usize,
        /// Where the prefix starts.
        offset: u64,
    },
    /// Tags read whole that would take more memory than the reader was told to hold.
    #[error(
        "nbt: the tags read whole by byte {offset} take more than this reader's limit of {limit} \
         bytes"
    )]
    HeldTooMuch {
        /// The most memory, in bytes, the tags may take.
        limit: usize,
        /// Where the reader stood when they passed it.
        offset: u64,
    },
    /// Compounds and lists nested deeper than the game itself reads.
    #[error("nbt: the tag at byte {offset} nests past {limit} compounds and lists")]
    TooDeep {
        /// The deepest nesting accepted.
        limit: usize,
        /// Where the tag that goes past it starts.
        offset: u64,
    },
    /// A string that is not Modified UTF-8 (Java) or UTF-8 (Bedrock), or holds a lone surrogate.
    #[error("nbt: the string at byte {offset} is not valid {encoding}")]
    InvalidString {
        /// `"Modified UTF-8"` or `"UTF-8"`.
        encoding: &'static str,
        /// Where the string's length prefix starts.
        offset: u64,
    },
    /// Input that ends before the root closes.
    #[error("nbt: the input ends at byte {offset}, before the root closes")]
    Truncated {
        /// How many bytes there were.
        offset: u64,
    },
    /// Input past the root, which [`NbtReader::finish`](crate::NbtReader::finish) refuses.
    #[error("nbt: the root closes at byte {offset}, and input follows it")]
    TrailingBytes {
        /// Where the first byte past the root sits.
        offset: u64,
    },
    /// A call on a reader that an earlier call failed on, whose bytes no longer line up with tags.
    #[error("nbt: the reader failed at byte {offset} and reads no further")]
    AfterFailure {
        /// Where the reader stood when it failed.
        offset: u64,
    },
    /// A failure of the stream the NBT is read from, such as gzip that does not decode or whose
    /// trailer does not match it.
    #[error("nbt I/O: {0}")]
    Io(#[from] std::io::Error),
}
