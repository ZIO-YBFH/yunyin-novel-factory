const SERVICE_NAME: &str = "YunyinNovelFactory.ApiProviders";

#[derive(Clone, Default)]
pub struct SystemKeyringVault;

pub trait ApiKeyVault {
    fn save_key(&self, provider_id: &str, api_key: &str) -> Result<(), String>;
    fn read_key(&self, provider_id: &str) -> Result<String, String>;
    fn delete_key(&self, provider_id: &str) -> Result<(), String>;
}

impl ApiKeyVault for SystemKeyringVault {
    fn save_key(&self, provider_id: &str, api_key: &str) -> Result<(), String> {
        let entry =
            keyring::Entry::new(SERVICE_NAME, provider_id).map_err(|error| error.to_string())?;
        entry
            .set_password(api_key)
            .map_err(|error| error.to_string())
    }

    fn read_key(&self, provider_id: &str) -> Result<String, String> {
        let entry =
            keyring::Entry::new(SERVICE_NAME, provider_id).map_err(|error| error.to_string())?;
        entry.get_password().map_err(|error| error.to_string())
    }

    fn delete_key(&self, provider_id: &str) -> Result<(), String> {
        let entry =
            keyring::Entry::new(SERVICE_NAME, provider_id).map_err(|error| error.to_string())?;
        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}
