use std::borrow::Cow;

use heed::{BytesDecode, BytesEncode};

pub struct RkyvCodec<T>(std::marker::PhantomData<T>);

impl<'a, T> BytesEncode<'a> for RkyvCodec<T>
where
    T: rkyv::Archive
        + 'a
        + for<'b> rkyv::Serialize<
            rancor::Strategy<
                rkyv::ser::Serializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'b>,
                    rkyv::ser::sharing::Share,
                >,
                rkyv::rancor::BoxedError,
            >,
        >,
{
    type EItem = T;

    fn bytes_encode(item: &'a Self::EItem) -> Result<Cow<'a, [u8]>, heed_traits::BoxedError> {
        let bytes = rkyv::api::high::to_bytes(item)
            .map_err(|e| -> heed_traits::BoxedError { Box::new(e) })?;

        Ok(Cow::Owned(bytes.into_vec()))
    }
}

impl<'a, T: 'a> BytesDecode<'a> for RkyvCodec<T>
where
    T: rkyv::Archive,
    <T as rkyv::Archive>::Archived: rkyv::Deserialize<T, rancor::Strategy<rkyv::de::Pool, rkyv::rancor::BoxedError>>
        + for<'b> rkyv::bytecheck::CheckBytes<
            rancor::Strategy<
                rkyv::validation::Validator<
                    rkyv::validation::archive::ArchiveValidator<'b>,
                    rkyv::validation::shared::SharedValidator,
                >,
                rkyv::rancor::BoxedError,
            >,
        >,
{
    type DItem = T;

    fn bytes_decode(bytes: &'a [u8]) -> Result<Self::DItem, heed_traits::BoxedError> {
        // alignment fix
        // let mut aligned_bytes = rkyv::util::AlignedVec::<{ core::mem::align_of::<usize>() }>::new();
        let mut aligned_bytes = rkyv::util::AlignedVec::<16>::new();
        aligned_bytes.extend_from_slice(&bytes);
        
        // using from_bytes
        let result = rkyv::api::high::from_bytes(&aligned_bytes)
            .map_err(|e| -> heed_traits::BoxedError { Box::new(e) })?;

        // as from_bytes does it
        // let mut pool = rkyv::de::Pool::default();
        // let result = rkyv::api::deserialize_using(
        //     rkyv::access::<T::Archived, rkyv::rancor::BoxedError>(&aligned_bytes)?,
        //     &mut pool,
        // )
        // .map_err(|e| -> heed_traits::BoxedError { Box::new(e) })?;

        // as from bytes does it, one level deeper
        // let archived = rkyv::access::<T::Archived, rkyv::rancor::BoxedError>(&aligned_bytes)
        //     .map_err(|e| -> heed_traits::BoxedError { Box::new(e) })?;

        // let mut pool = rkyv::de::Pool::new();
        // let result = rkyv::Deserialize::deserialize(archived, rancor::Strategy::wrap(&mut pool))
        //     .map_err(|e| -> heed_traits::BoxedError { Box::new(e) })?;

        Ok(result)
    }
}

unsafe impl<T> Send for RkyvCodec<T> {}

unsafe impl<T> Sync for RkyvCodec<T> {}
