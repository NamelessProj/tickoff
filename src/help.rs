use crate::class::HasId;

pub fn get_id<T: HasId>(list: &[T]) -> u32 {
    list.last().map(|t| t.id() + 1).unwrap_or(1)
} 