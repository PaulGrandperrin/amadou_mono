// #![allow(dead_code)]
use std::{
  fmt,
  marker::PhantomData,
  ops::{Deref, DerefMut},
};

use borsh::{BorshDeserialize, BorshSerialize};
use color_eyre::eyre;

// NOTE look into derive_more, nutype, synonym and newtype_derive_2018
// TODO read https://www.howtocodeit.com/articles/ultimate-guide-rust-newtypes

// #[derive(BorshSerialize, BorshDeserialize)]
pub struct BytesOf<T>(Vec<u8>, PhantomData<T>);

// maybe that's too generic
impl<T: Into<Vec<u8>>, P> From<T> for BytesOf<P> {
  fn from(b: T) -> Self {
    BytesOf(b.into(), PhantomData)
  }
}

impl<M> Clone for BytesOf<M> {
  fn clone(&self) -> Self {
    Self(self.0.clone(), PhantomData)
  }
}

impl<M> BytesOf<M> {
  //   pub fn new() -> Self {
  //     BytesOf::from(Vec::new())
  //   }

  //   pub fn with_capacity(cap: usize) -> Self {
  //     BytesOf::from(Vec::with_capacity(cap))
  //   }

  //   pub fn as_slice(&self) -> &[u8] {
  //     &self.0
  //   }

  //   pub fn as_mut_slice(&mut self) -> &mut [u8] {
  //     &mut self.0
  //   }

  //   pub fn as_vec(&self) -> &Vec<u8> {
  //     &self.0
  //   }

  //   pub fn as_mut_vec(&mut self) -> &mut Vec<u8> {
  //     &mut self.0
  //   }

  // sometimes type inference needs a little help
  pub fn into_vec(self) -> Vec<u8> {
    self.0
  }

  //   // sometimes type inference needs a little help
  //   pub fn from_vec(v: Vec<u8>) -> Self {
  //     v.into()
  //   }
}

impl<M> fmt::Debug for BytesOf<M> {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    // fmt::Debug::fmt(&self.0, f)
    write!(f, "Bytes({}B)", self.0.len())
    // f.debug_struct("Bytes")
    //   .field("len", &self.0.len())
    //   // .field("data", &self.0.as_slice())
    //   .finish()
  }
}

impl<M> AsRef<[u8]> for BytesOf<M> {
  fn as_ref(&self) -> &[u8] {
    &self.0
  }
}

impl<M> AsMut<[u8]> for BytesOf<M> {
  fn as_mut(&mut self) -> &mut [u8] {
    &mut self.0
  }
}

impl<M> Deref for BytesOf<M> {
  type Target = Vec<u8>;

  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

impl<M> DerefMut for BytesOf<M> {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.0
  }
}

impl<Rhs, M> PartialEq<Rhs> for BytesOf<M>
where
  Rhs: ?Sized + AsRef<[u8]>,
{
  fn eq(&self, other: &Rhs) -> bool {
    self.as_ref().eq(other.as_ref())
  }
}

// impl<Rhs, M> PartialOrd<Rhs> for BytesOf<M>
// where
//   Rhs: ?Sized + AsRef<[u8]>,
// {
//   fn partial_cmp(&self, other: &Rhs) -> Option<Ordering> {
//     self.as_ref().partial_cmp(other.as_ref())
//   }
// }

// impl<M> Hash for BytesOf<M> {
//   fn hash<H: Hasher>(&self, state: &mut H) {
//     self.0.hash(state);
//   }
// }

// impl<M> IntoIterator for BytesOf<M> {
//   type Item = u8;
//   type IntoIter = <Vec<u8> as IntoIterator>::IntoIter;

//   fn into_iter(self) -> Self::IntoIter {
//     self.0.into_iter()
//   }
// }

// impl<'a, M> IntoIterator for &'a BytesOf<M> {
//   type Item = &'a u8;
//   type IntoIter = <&'a [u8] as IntoIterator>::IntoIter;

//   fn into_iter(self) -> Self::IntoIter {
//     self.0.iter()
//   }
// }

// impl<'a, M> IntoIterator for &'a mut BytesOf<M> {
//   type Item = &'a mut u8;
//   type IntoIter = <&'a mut [u8] as IntoIterator>::IntoIter;

//   fn into_iter(self) -> Self::IntoIter {
//     self.0.iter_mut()
//   }
// }

impl<M> BorshSerialize for BytesOf<M> {
  fn serialize<W: std::io::Write>(&self, writer: &mut W) -> std::io::Result<()> {
    self.0.serialize(writer)
  }
}

impl<M> BorshDeserialize for BytesOf<M> {
  fn deserialize_reader<R: std::io::Read>(reader: &mut R) -> std::io::Result<Self> {
    let v = BorshDeserialize::deserialize_reader(reader)?;
    Ok(Self(v, PhantomData))
  }
}

// impl<M> Serialize for BytesOf<M> {
//   fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
//   where
//     S: Serializer,
//   {
//     serializer.serialize_bytes(&self.0)
//   }
// }

// struct BytesOfVisitor<M>(PhantomData<M>);

// impl<'de, M> Visitor<'de> for BytesOfVisitor<M> {
//   type Value = BytesOf<M>;

//   fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
//     formatter.write_str("byte array")
//   }

//   fn visit_seq<V>(self, mut visitor: V) -> Result<Self::Value, V::Error>
//   where
//     V: SeqAccess<'de>,
//   {
//     let len = cmp::min(visitor.size_hint().unwrap_or(0), 4096);
//     let mut bytes = Vec::with_capacity(len);

//     while let Some(b) = visitor.next_element()? {
//       bytes.push(b);
//     }

//     Ok(BytesOf::from(bytes))
//   }

//   fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
//   where
//     E: serde::de::Error,
//   {
//     Ok(BytesOf::from(v))
//   }

//   fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
//   where
//     E: serde::de::Error,
//   {
//     Ok(BytesOf::from(v))
//   }

//   fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
//   where
//     E: serde::de::Error,
//   {
//     Ok(BytesOf::from(v))
//   }

//   fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
//   where
//     E: serde::de::Error,
//   {
//     Ok(BytesOf::from(v))
//   }
// }

// impl<'de, M> Deserialize<'de> for BytesOf<M> {
//   fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
//   where
//     D: Deserializer<'de>,
//   {
//     deserializer.deserialize_byte_buf(BytesOfVisitor(PhantomData))
//   }
// }

/// Trait for packing (serializing) any data struct to a [`BytesOf`].
pub trait Packable: BorshSerialize + BorshDeserialize + Sized {
  type PackedNewtype;
  fn pack(&self) -> eyre::Result<BytesOf<Self::PackedNewtype>> {
    Ok(BytesOf(borsh::to_vec(self)?, PhantomData))
  }

  fn from_packed(bytes: &BytesOf<Self::PackedNewtype>) -> eyre::Result<Self> {
    bytes.unpack()
  }
}

impl<M> BytesOf<M> {
  pub fn unpack<T>(&self) -> eyre::Result<T>
  where
    T: Packable<PackedNewtype = M>,
  {
    Ok(borsh::from_slice(&self.0)?)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  enum Masterkey {}

  #[test]
  fn bytes_of_newtype() {
    let plain_type = vec![1, 2, 3];
    let new_type = BytesOf::<Masterkey>::from(plain_type.clone());

    let plain_type_ser = borsh::to_vec(&plain_type).unwrap();
    let new_type_ser = borsh::to_vec(&new_type).unwrap();

    assert_eq!(plain_type_ser, new_type_ser);

    let plain_type = borsh::from_slice::<Vec<u8>>(&plain_type_ser).unwrap();
    let new_type = borsh::from_slice::<BytesOf<Masterkey>>(&new_type_ser).unwrap();

    assert_eq!(plain_type, new_type.into_vec());
  }

  #[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
  struct Person {
    name: String,
    age: u8,
  }

  enum PersonErased {}
  impl Packable for Person {
    type PackedNewtype = PersonErased;
  }

  #[test]
  fn bytes_of_struct() {
    let og = Person {
      name: "Paul".to_owned(),
      age: 34,
    };
    let packed = og.pack().unwrap();
    let unpacked = packed.unpack().unwrap();

    assert_eq!(og, unpacked);
  }
}
