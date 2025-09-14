// * Functions for reading and writing java data types
use std::io;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_byteorder::{AsyncReadBytesExt, AsyncWriteBytesExt, BigEndian};

#[allow(async_fn_in_trait)]
pub trait AsyncReadJavaExt : AsyncRead + Unpin {
    async fn read_string16(&mut self) -> io::Result<String> {
        let len = self.read_i16::<BigEndian>().await? as usize;
        let mut buf = Vec::with_capacity(len);

        for _ in 0..len {
            let code_unit = self.read_u16::<BigEndian>().await?;
            buf.push(code_unit);
        }

        String::from_utf16(&buf).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "Invalid UTF-16 string")
        })
    }

    async fn read_u8(&mut self) -> io::Result<u8> {
        Ok(AsyncReadBytesExt::read_u8(self).await?)
    }

    async fn read_short(&mut self) -> io::Result<i16> {
        Ok(self.read_i16::<BigEndian>().await?)
    }

    async fn read_byte(&mut self) -> io::Result<i8> {
        Ok(self.read_i8().await?)
    }
    
    async fn read_int(&mut self) -> io::Result<i32> {
        Ok(self.read_i32::<BigEndian>().await?)
    }

    async fn read_long(&mut self) -> io::Result<i64> {
        Ok(self.read_i64::<BigEndian>().await?)
    }

    async fn read_float(&mut self) -> io::Result<u32> {
        Ok(self.read_u32::<BigEndian>().await?)
    }

    async fn read_double(&mut self) -> io::Result<u64> {
        Ok(self.read_u64::<BigEndian>().await?)
    }

    async fn read_bool(&mut self) -> io::Result<bool> {
        let byte = self.read_u8().await?;
        Ok(byte != 0)
    }
}

#[allow(async_fn_in_trait)]
pub trait AsyncWriteJavaExt : AsyncWrite + Unpin {
    async fn write_u8(&mut self, value: u8) -> io::Result<()> {
        AsyncWriteBytesExt::write_u8(self, value).await?;
        Ok(())
    }

    async fn write_short(&mut self, value: i16) -> io::Result<()> {
        self.write_i16::<BigEndian>(value).await?;
        Ok(())
    }

    async fn write_string16(&mut self, value: &str) -> io::Result<()> {
        let len = value.chars().map(|c| c.len_utf16()).sum::<usize>();

        self.write_short(len as i16).await?;
        for code in value.encode_utf16() {
            self.write_u16::<BigEndian>(code).await?;
        }

        Ok(())
    }

    async fn write_byte(&mut self, value: i8) -> io::Result<()> {
        self.write_i8(value).await?;
        Ok(())
    }
    
    async fn write_int(&mut self, value: i32) -> io::Result<()> {
        self.write_i32::<BigEndian>(value).await?;
        Ok(())
    }

    async fn write_long(&mut self, value: i64) -> io::Result<()> {
        self.write_i64::<BigEndian>(value).await?;
        Ok(())
    }

    async fn write_float(&mut self, value: u32) -> io::Result<()> {
        self.write_u32::<BigEndian>(value).await?;
        Ok(())
    }

    async fn write_double(&mut self, value: u64) -> io::Result<()> {
        self.write_u64::<BigEndian>(value).await?;
        Ok(())
    }

    async fn write_bool(&mut self, value: bool) -> io::Result<()> {
        self.write_i8(value as i8).await?;
        Ok(())
    }

    async fn flush(&mut self) -> io::Result<()> {
        use tokio::io::AsyncWriteExt;
        Ok(AsyncWriteExt::flush(self).await?)
    }
}

impl<T: AsyncRead + Unpin> AsyncReadJavaExt for T {}
impl<T: AsyncWrite + Unpin> AsyncWriteJavaExt for T {}