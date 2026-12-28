// @generated
impl serde::Serialize for CertificateRenewalCloseReason {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "CERTIFICATE_RENEWAL_CLOSE_REASON_UNSPECIFIED",
            Self::Expired => "CERTIFICATE_RENEWAL_CLOSE_REASON_EXPIRED",
            Self::Superseded => "CERTIFICATE_RENEWAL_CLOSE_REASON_SUPERSEDED",
            Self::Aborted => "CERTIFICATE_RENEWAL_CLOSE_REASON_ABORTED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalCloseReason {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "CERTIFICATE_RENEWAL_CLOSE_REASON_UNSPECIFIED",
            "CERTIFICATE_RENEWAL_CLOSE_REASON_EXPIRED",
            "CERTIFICATE_RENEWAL_CLOSE_REASON_SUPERSEDED",
            "CERTIFICATE_RENEWAL_CLOSE_REASON_ABORTED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalCloseReason;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "CERTIFICATE_RENEWAL_CLOSE_REASON_UNSPECIFIED" => Ok(CertificateRenewalCloseReason::Unspecified),
                    "CERTIFICATE_RENEWAL_CLOSE_REASON_EXPIRED" => Ok(CertificateRenewalCloseReason::Expired),
                    "CERTIFICATE_RENEWAL_CLOSE_REASON_SUPERSEDED" => Ok(CertificateRenewalCloseReason::Superseded),
                    "CERTIFICATE_RENEWAL_CLOSE_REASON_ABORTED" => Ok(CertificateRenewalCloseReason::Aborted),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for CertificateRenewalEntry {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.entry_id.is_empty() {
            len += 1;
        }
        if !self.entry_digest.is_empty() {
            len += 1;
        }
        if !self.profile.is_empty() {
            len += 1;
        }
        if self.expected_key.is_some() {
            len += 1;
        }
        if !self.csr_der.is_empty() {
            len += 1;
        }
        if !self.tbs_der.is_empty() {
            len += 1;
        }
        if !self.expected_prior_version.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.CertificateRenewalEntry", len)?;
        if !self.entry_id.is_empty() {
            struct_ser.serialize_field("entry_id", &self.entry_id)?;
        }
        if !self.entry_digest.is_empty() {
            struct_ser.serialize_field("entry_digest", &self.entry_digest)?;
        }
        if !self.profile.is_empty() {
            struct_ser.serialize_field("profile", &self.profile)?;
        }
        if let Some(v) = self.expected_key.as_ref() {
            struct_ser.serialize_field("expected_key", v)?;
        }
        if !self.csr_der.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("csr_der", pbjson::private::base64::encode(&self.csr_der).as_str())?;
        }
        if !self.tbs_der.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("tbs_der", pbjson::private::base64::encode(&self.tbs_der).as_str())?;
        }
        if !self.expected_prior_version.is_empty() {
            struct_ser.serialize_field("expected_prior_version", &self.expected_prior_version)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalEntry {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "entry_id",
            "entryId",
            "entry_digest",
            "entryDigest",
            "profile",
            "expected_key",
            "expectedKey",
            "csr_der",
            "csrDer",
            "tbs_der",
            "tbsDer",
            "expected_prior_version",
            "expectedPriorVersion",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EntryId,
            EntryDigest,
            Profile,
            ExpectedKey,
            CsrDer,
            TbsDer,
            ExpectedPriorVersion,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "entryId" | "entry_id" => Ok(GeneratedField::EntryId),
                            "entryDigest" | "entry_digest" => Ok(GeneratedField::EntryDigest),
                            "profile" => Ok(GeneratedField::Profile),
                            "expectedKey" | "expected_key" => Ok(GeneratedField::ExpectedKey),
                            "csrDer" | "csr_der" => Ok(GeneratedField::CsrDer),
                            "tbsDer" | "tbs_der" => Ok(GeneratedField::TbsDer),
                            "expectedPriorVersion" | "expected_prior_version" => Ok(GeneratedField::ExpectedPriorVersion),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalEntry;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.CertificateRenewalEntry")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CertificateRenewalEntry, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut entry_id__ = None;
                let mut entry_digest__ = None;
                let mut profile__ = None;
                let mut expected_key__ = None;
                let mut csr_der__ = None;
                let mut tbs_der__ = None;
                let mut expected_prior_version__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EntryId => {
                            if entry_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryId"));
                            }
                            entry_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EntryDigest => {
                            if entry_digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryDigest"));
                            }
                            entry_digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Profile => {
                            if profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profile"));
                            }
                            profile__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedKey => {
                            if expected_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedKey"));
                            }
                            expected_key__ = map_.next_value()?;
                        }
                        GeneratedField::CsrDer => {
                            if csr_der__.is_some() {
                                return Err(serde::de::Error::duplicate_field("csrDer"));
                            }
                            csr_der__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TbsDer => {
                            if tbs_der__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tbsDer"));
                            }
                            tbs_der__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ExpectedPriorVersion => {
                            if expected_prior_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedPriorVersion"));
                            }
                            expected_prior_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CertificateRenewalEntry {
                    entry_id: entry_id__.unwrap_or_default(),
                    entry_digest: entry_digest__.unwrap_or_default(),
                    profile: profile__.unwrap_or_default(),
                    expected_key: expected_key__,
                    csr_der: csr_der__.unwrap_or_default(),
                    tbs_der: tbs_der__.unwrap_or_default(),
                    expected_prior_version: expected_prior_version__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.CertificateRenewalEntry", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CertificateRenewalEntryStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.entry_id.is_empty() {
            len += 1;
        }
        if !self.entry_digest.is_empty() {
            len += 1;
        }
        if self.signed {
            len += 1;
        }
        if self.staged {
            len += 1;
        }
        if self.uploaded {
            len += 1;
        }
        if self.activated {
            len += 1;
        }
        if !self.staged_certificate_fingerprint.is_empty() {
            len += 1;
        }
        if !self.observed_certificate_fingerprints.is_empty() {
            len += 1;
        }
        if self.observed_at.is_some() {
            len += 1;
        }
        if !self.installed_version.is_empty() {
            len += 1;
        }
        if self.install_error != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.CertificateRenewalEntryStatus", len)?;
        if !self.entry_id.is_empty() {
            struct_ser.serialize_field("entry_id", &self.entry_id)?;
        }
        if !self.entry_digest.is_empty() {
            struct_ser.serialize_field("entry_digest", &self.entry_digest)?;
        }
        if self.signed {
            struct_ser.serialize_field("signed", &self.signed)?;
        }
        if self.staged {
            struct_ser.serialize_field("staged", &self.staged)?;
        }
        if self.uploaded {
            struct_ser.serialize_field("uploaded", &self.uploaded)?;
        }
        if self.activated {
            struct_ser.serialize_field("activated", &self.activated)?;
        }
        if !self.staged_certificate_fingerprint.is_empty() {
            struct_ser.serialize_field("staged_certificate_fingerprint", &self.staged_certificate_fingerprint)?;
        }
        if !self.observed_certificate_fingerprints.is_empty() {
            struct_ser.serialize_field("observed_certificate_fingerprints", &self.observed_certificate_fingerprints)?;
        }
        if let Some(v) = self.observed_at.as_ref() {
            struct_ser.serialize_field("observed_at", v)?;
        }
        if !self.installed_version.is_empty() {
            struct_ser.serialize_field("installed_version", &self.installed_version)?;
        }
        if self.install_error != 0 {
            let v = CertificateRenewalErrorCode::try_from(self.install_error)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.install_error)))?;
            struct_ser.serialize_field("install_error", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalEntryStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "entry_id",
            "entryId",
            "entry_digest",
            "entryDigest",
            "signed",
            "staged",
            "uploaded",
            "activated",
            "staged_certificate_fingerprint",
            "stagedCertificateFingerprint",
            "observed_certificate_fingerprints",
            "observedCertificateFingerprints",
            "observed_at",
            "observedAt",
            "installed_version",
            "installedVersion",
            "install_error",
            "installError",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EntryId,
            EntryDigest,
            Signed,
            Staged,
            Uploaded,
            Activated,
            StagedCertificateFingerprint,
            ObservedCertificateFingerprints,
            ObservedAt,
            InstalledVersion,
            InstallError,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "entryId" | "entry_id" => Ok(GeneratedField::EntryId),
                            "entryDigest" | "entry_digest" => Ok(GeneratedField::EntryDigest),
                            "signed" => Ok(GeneratedField::Signed),
                            "staged" => Ok(GeneratedField::Staged),
                            "uploaded" => Ok(GeneratedField::Uploaded),
                            "activated" => Ok(GeneratedField::Activated),
                            "stagedCertificateFingerprint" | "staged_certificate_fingerprint" => Ok(GeneratedField::StagedCertificateFingerprint),
                            "observedCertificateFingerprints" | "observed_certificate_fingerprints" => Ok(GeneratedField::ObservedCertificateFingerprints),
                            "observedAt" | "observed_at" => Ok(GeneratedField::ObservedAt),
                            "installedVersion" | "installed_version" => Ok(GeneratedField::InstalledVersion),
                            "installError" | "install_error" => Ok(GeneratedField::InstallError),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalEntryStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.CertificateRenewalEntryStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CertificateRenewalEntryStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut entry_id__ = None;
                let mut entry_digest__ = None;
                let mut signed__ = None;
                let mut staged__ = None;
                let mut uploaded__ = None;
                let mut activated__ = None;
                let mut staged_certificate_fingerprint__ = None;
                let mut observed_certificate_fingerprints__ = None;
                let mut observed_at__ = None;
                let mut installed_version__ = None;
                let mut install_error__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EntryId => {
                            if entry_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryId"));
                            }
                            entry_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EntryDigest => {
                            if entry_digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryDigest"));
                            }
                            entry_digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Signed => {
                            if signed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signed"));
                            }
                            signed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Staged => {
                            if staged__.is_some() {
                                return Err(serde::de::Error::duplicate_field("staged"));
                            }
                            staged__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Uploaded => {
                            if uploaded__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uploaded"));
                            }
                            uploaded__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Activated => {
                            if activated__.is_some() {
                                return Err(serde::de::Error::duplicate_field("activated"));
                            }
                            activated__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StagedCertificateFingerprint => {
                            if staged_certificate_fingerprint__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stagedCertificateFingerprint"));
                            }
                            staged_certificate_fingerprint__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ObservedCertificateFingerprints => {
                            if observed_certificate_fingerprints__.is_some() {
                                return Err(serde::de::Error::duplicate_field("observedCertificateFingerprints"));
                            }
                            observed_certificate_fingerprints__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ObservedAt => {
                            if observed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("observedAt"));
                            }
                            observed_at__ = map_.next_value()?;
                        }
                        GeneratedField::InstalledVersion => {
                            if installed_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installedVersion"));
                            }
                            installed_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstallError => {
                            if install_error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installError"));
                            }
                            install_error__ = Some(map_.next_value::<CertificateRenewalErrorCode>()? as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CertificateRenewalEntryStatus {
                    entry_id: entry_id__.unwrap_or_default(),
                    entry_digest: entry_digest__.unwrap_or_default(),
                    signed: signed__.unwrap_or_default(),
                    staged: staged__.unwrap_or_default(),
                    uploaded: uploaded__.unwrap_or_default(),
                    activated: activated__.unwrap_or_default(),
                    staged_certificate_fingerprint: staged_certificate_fingerprint__.unwrap_or_default(),
                    observed_certificate_fingerprints: observed_certificate_fingerprints__.unwrap_or_default(),
                    observed_at: observed_at__,
                    installed_version: installed_version__.unwrap_or_default(),
                    install_error: install_error__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.CertificateRenewalEntryStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CertificateRenewalError {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.code != 0 {
            len += 1;
        }
        if !self.entry_id.is_empty() {
            len += 1;
        }
        if self.current_generation != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.CertificateRenewalError", len)?;
        if self.code != 0 {
            let v = CertificateRenewalErrorCode::try_from(self.code)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.code)))?;
            struct_ser.serialize_field("code", &v)?;
        }
        if !self.entry_id.is_empty() {
            struct_ser.serialize_field("entry_id", &self.entry_id)?;
        }
        if self.current_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("current_generation", ToString::to_string(&self.current_generation).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "entry_id",
            "entryId",
            "current_generation",
            "currentGeneration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            EntryId,
            CurrentGeneration,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "code" => Ok(GeneratedField::Code),
                            "entryId" | "entry_id" => Ok(GeneratedField::EntryId),
                            "currentGeneration" | "current_generation" => Ok(GeneratedField::CurrentGeneration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.CertificateRenewalError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CertificateRenewalError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut entry_id__ = None;
                let mut current_generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value::<CertificateRenewalErrorCode>()? as i32);
                        }
                        GeneratedField::EntryId => {
                            if entry_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryId"));
                            }
                            entry_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentGeneration => {
                            if current_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentGeneration"));
                            }
                            current_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CertificateRenewalError {
                    code: code__.unwrap_or_default(),
                    entry_id: entry_id__.unwrap_or_default(),
                    current_generation: current_generation__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.CertificateRenewalError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CertificateRenewalErrorCode {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "CERTIFICATE_RENEWAL_ERROR_CODE_UNSPECIFIED",
            Self::InvalidRequest => "CERTIFICATE_RENEWAL_ERROR_CODE_INVALID_REQUEST",
            Self::PermissionDenied => "CERTIFICATE_RENEWAL_ERROR_CODE_PERMISSION_DENIED",
            Self::OperationNotFound => "CERTIFICATE_RENEWAL_ERROR_CODE_OPERATION_NOT_FOUND",
            Self::IdempotencyConflict => "CERTIFICATE_RENEWAL_ERROR_CODE_IDEMPOTENCY_CONFLICT",
            Self::OperationInProgress => "CERTIFICATE_RENEWAL_ERROR_CODE_OPERATION_IN_PROGRESS",
            Self::GenerationMismatch => "CERTIFICATE_RENEWAL_ERROR_CODE_GENERATION_MISMATCH",
            Self::Superseded => "CERTIFICATE_RENEWAL_ERROR_CODE_SUPERSEDED",
            Self::Expired => "CERTIFICATE_RENEWAL_ERROR_CODE_EXPIRED",
            Self::Aborted => "CERTIFICATE_RENEWAL_ERROR_CODE_ABORTED",
            Self::NotStaged => "CERTIFICATE_RENEWAL_ERROR_CODE_NOT_STAGED",
            Self::ResultConflict => "CERTIFICATE_RENEWAL_ERROR_CODE_RESULT_CONFLICT",
            Self::PinChanged => "CERTIFICATE_RENEWAL_ERROR_CODE_PIN_CHANGED",
            Self::PriorVersionChanged => "CERTIFICATE_RENEWAL_ERROR_CODE_PRIOR_VERSION_CHANGED",
            Self::EntrySetMismatch => "CERTIFICATE_RENEWAL_ERROR_CODE_ENTRY_SET_MISMATCH",
            Self::EntryDigestMismatch => "CERTIFICATE_RENEWAL_ERROR_CODE_ENTRY_DIGEST_MISMATCH",
            Self::CertificateInvalid => "CERTIFICATE_RENEWAL_ERROR_CODE_CERTIFICATE_INVALID",
            Self::Unavailable => "CERTIFICATE_RENEWAL_ERROR_CODE_UNAVAILABLE",
            Self::UploadFailed => "CERTIFICATE_RENEWAL_ERROR_CODE_UPLOAD_FAILED",
            Self::UploadOutcomeUnknown => "CERTIFICATE_RENEWAL_ERROR_CODE_UPLOAD_OUTCOME_UNKNOWN",
            Self::ActivationNotObserved => "CERTIFICATE_RENEWAL_ERROR_CODE_ACTIVATION_NOT_OBSERVED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalErrorCode {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "CERTIFICATE_RENEWAL_ERROR_CODE_UNSPECIFIED",
            "CERTIFICATE_RENEWAL_ERROR_CODE_INVALID_REQUEST",
            "CERTIFICATE_RENEWAL_ERROR_CODE_PERMISSION_DENIED",
            "CERTIFICATE_RENEWAL_ERROR_CODE_OPERATION_NOT_FOUND",
            "CERTIFICATE_RENEWAL_ERROR_CODE_IDEMPOTENCY_CONFLICT",
            "CERTIFICATE_RENEWAL_ERROR_CODE_OPERATION_IN_PROGRESS",
            "CERTIFICATE_RENEWAL_ERROR_CODE_GENERATION_MISMATCH",
            "CERTIFICATE_RENEWAL_ERROR_CODE_SUPERSEDED",
            "CERTIFICATE_RENEWAL_ERROR_CODE_EXPIRED",
            "CERTIFICATE_RENEWAL_ERROR_CODE_ABORTED",
            "CERTIFICATE_RENEWAL_ERROR_CODE_NOT_STAGED",
            "CERTIFICATE_RENEWAL_ERROR_CODE_RESULT_CONFLICT",
            "CERTIFICATE_RENEWAL_ERROR_CODE_PIN_CHANGED",
            "CERTIFICATE_RENEWAL_ERROR_CODE_PRIOR_VERSION_CHANGED",
            "CERTIFICATE_RENEWAL_ERROR_CODE_ENTRY_SET_MISMATCH",
            "CERTIFICATE_RENEWAL_ERROR_CODE_ENTRY_DIGEST_MISMATCH",
            "CERTIFICATE_RENEWAL_ERROR_CODE_CERTIFICATE_INVALID",
            "CERTIFICATE_RENEWAL_ERROR_CODE_UNAVAILABLE",
            "CERTIFICATE_RENEWAL_ERROR_CODE_UPLOAD_FAILED",
            "CERTIFICATE_RENEWAL_ERROR_CODE_UPLOAD_OUTCOME_UNKNOWN",
            "CERTIFICATE_RENEWAL_ERROR_CODE_ACTIVATION_NOT_OBSERVED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalErrorCode;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "CERTIFICATE_RENEWAL_ERROR_CODE_UNSPECIFIED" => Ok(CertificateRenewalErrorCode::Unspecified),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_INVALID_REQUEST" => Ok(CertificateRenewalErrorCode::InvalidRequest),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_PERMISSION_DENIED" => Ok(CertificateRenewalErrorCode::PermissionDenied),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_OPERATION_NOT_FOUND" => Ok(CertificateRenewalErrorCode::OperationNotFound),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_IDEMPOTENCY_CONFLICT" => Ok(CertificateRenewalErrorCode::IdempotencyConflict),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_OPERATION_IN_PROGRESS" => Ok(CertificateRenewalErrorCode::OperationInProgress),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_GENERATION_MISMATCH" => Ok(CertificateRenewalErrorCode::GenerationMismatch),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_SUPERSEDED" => Ok(CertificateRenewalErrorCode::Superseded),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_EXPIRED" => Ok(CertificateRenewalErrorCode::Expired),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_ABORTED" => Ok(CertificateRenewalErrorCode::Aborted),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_NOT_STAGED" => Ok(CertificateRenewalErrorCode::NotStaged),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_RESULT_CONFLICT" => Ok(CertificateRenewalErrorCode::ResultConflict),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_PIN_CHANGED" => Ok(CertificateRenewalErrorCode::PinChanged),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_PRIOR_VERSION_CHANGED" => Ok(CertificateRenewalErrorCode::PriorVersionChanged),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_ENTRY_SET_MISMATCH" => Ok(CertificateRenewalErrorCode::EntrySetMismatch),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_ENTRY_DIGEST_MISMATCH" => Ok(CertificateRenewalErrorCode::EntryDigestMismatch),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_CERTIFICATE_INVALID" => Ok(CertificateRenewalErrorCode::CertificateInvalid),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_UNAVAILABLE" => Ok(CertificateRenewalErrorCode::Unavailable),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_UPLOAD_FAILED" => Ok(CertificateRenewalErrorCode::UploadFailed),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_UPLOAD_OUTCOME_UNKNOWN" => Ok(CertificateRenewalErrorCode::UploadOutcomeUnknown),
                    "CERTIFICATE_RENEWAL_ERROR_CODE_ACTIVATION_NOT_OBSERVED" => Ok(CertificateRenewalErrorCode::ActivationNotObserved),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for CertificateRenewalKey {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.key_id.is_empty() {
            len += 1;
        }
        if !self.public_key_fingerprint.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.CertificateRenewalKey", len)?;
        if !self.key_id.is_empty() {
            struct_ser.serialize_field("key_id", &self.key_id)?;
        }
        if !self.public_key_fingerprint.is_empty() {
            struct_ser.serialize_field("public_key_fingerprint", &self.public_key_fingerprint)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalKey {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "key_id",
            "keyId",
            "public_key_fingerprint",
            "publicKeyFingerprint",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            KeyId,
            PublicKeyFingerprint,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "keyId" | "key_id" => Ok(GeneratedField::KeyId),
                            "publicKeyFingerprint" | "public_key_fingerprint" => Ok(GeneratedField::PublicKeyFingerprint),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalKey;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.CertificateRenewalKey")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CertificateRenewalKey, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut key_id__ = None;
                let mut public_key_fingerprint__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::KeyId => {
                            if key_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keyId"));
                            }
                            key_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PublicKeyFingerprint => {
                            if public_key_fingerprint__.is_some() {
                                return Err(serde::de::Error::duplicate_field("publicKeyFingerprint"));
                            }
                            public_key_fingerprint__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CertificateRenewalKey {
                    key_id: key_id__.unwrap_or_default(),
                    public_key_fingerprint: public_key_fingerprint__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.CertificateRenewalKey", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CertificateRenewalOperation {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.operation_id.is_empty() {
            len += 1;
        }
        if !self.issuer.is_empty() {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        if self.operator.is_some() {
            len += 1;
        }
        if self.issued_at.is_some() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        if !self.entries.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.CertificateRenewalOperation", len)?;
        if !self.operation_id.is_empty() {
            struct_ser.serialize_field("operation_id", &self.operation_id)?;
        }
        if !self.issuer.is_empty() {
            struct_ser.serialize_field("issuer", &self.issuer)?;
        }
        if self.generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("generation", ToString::to_string(&self.generation).as_str())?;
        }
        if let Some(v) = self.operator.as_ref() {
            struct_ser.serialize_field("operator", v)?;
        }
        if let Some(v) = self.issued_at.as_ref() {
            struct_ser.serialize_field("issued_at", v)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        if !self.entries.is_empty() {
            struct_ser.serialize_field("entries", &self.entries)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalOperation {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "operation_id",
            "operationId",
            "issuer",
            "generation",
            "operator",
            "issued_at",
            "issuedAt",
            "expires_at",
            "expiresAt",
            "entries",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            OperationId,
            Issuer,
            Generation,
            Operator,
            IssuedAt,
            ExpiresAt,
            Entries,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "operationId" | "operation_id" => Ok(GeneratedField::OperationId),
                            "issuer" => Ok(GeneratedField::Issuer),
                            "generation" => Ok(GeneratedField::Generation),
                            "operator" => Ok(GeneratedField::Operator),
                            "issuedAt" | "issued_at" => Ok(GeneratedField::IssuedAt),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "entries" => Ok(GeneratedField::Entries),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalOperation;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.CertificateRenewalOperation")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CertificateRenewalOperation, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut operation_id__ = None;
                let mut issuer__ = None;
                let mut generation__ = None;
                let mut operator__ = None;
                let mut issued_at__ = None;
                let mut expires_at__ = None;
                let mut entries__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::OperationId => {
                            if operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operationId"));
                            }
                            operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Issuer => {
                            if issuer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("issuer"));
                            }
                            issuer__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Operator => {
                            if operator__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operator"));
                            }
                            operator__ = map_.next_value()?;
                        }
                        GeneratedField::IssuedAt => {
                            if issued_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("issuedAt"));
                            }
                            issued_at__ = map_.next_value()?;
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::Entries => {
                            if entries__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entries"));
                            }
                            entries__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CertificateRenewalOperation {
                    operation_id: operation_id__.unwrap_or_default(),
                    issuer: issuer__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    operator: operator__,
                    issued_at: issued_at__,
                    expires_at: expires_at__,
                    entries: entries__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.CertificateRenewalOperation", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CertificateRenewalOperator {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.identity_issuer.is_empty() {
            len += 1;
        }
        if !self.subject.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.CertificateRenewalOperator", len)?;
        if !self.identity_issuer.is_empty() {
            struct_ser.serialize_field("identity_issuer", &self.identity_issuer)?;
        }
        if !self.subject.is_empty() {
            struct_ser.serialize_field("subject", &self.subject)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalOperator {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "identity_issuer",
            "identityIssuer",
            "subject",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdentityIssuer,
            Subject,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "identityIssuer" | "identity_issuer" => Ok(GeneratedField::IdentityIssuer),
                            "subject" => Ok(GeneratedField::Subject),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalOperator;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.CertificateRenewalOperator")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CertificateRenewalOperator, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut identity_issuer__ = None;
                let mut subject__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdentityIssuer => {
                            if identity_issuer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("identityIssuer"));
                            }
                            identity_issuer__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Subject => {
                            if subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subject"));
                            }
                            subject__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CertificateRenewalOperator {
                    identity_issuer: identity_issuer__.unwrap_or_default(),
                    subject: subject__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.CertificateRenewalOperator", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CertificateRenewalState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "CERTIFICATE_RENEWAL_STATE_UNSPECIFIED",
            Self::Pending => "CERTIFICATE_RENEWAL_STATE_PENDING",
            Self::Staged => "CERTIFICATE_RENEWAL_STATE_STAGED",
            Self::PartialInstall => "CERTIFICATE_RENEWAL_STATE_PARTIAL_INSTALL",
            Self::Completed => "CERTIFICATE_RENEWAL_STATE_COMPLETED",
            Self::Closed => "CERTIFICATE_RENEWAL_STATE_CLOSED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "CERTIFICATE_RENEWAL_STATE_UNSPECIFIED",
            "CERTIFICATE_RENEWAL_STATE_PENDING",
            "CERTIFICATE_RENEWAL_STATE_STAGED",
            "CERTIFICATE_RENEWAL_STATE_PARTIAL_INSTALL",
            "CERTIFICATE_RENEWAL_STATE_COMPLETED",
            "CERTIFICATE_RENEWAL_STATE_CLOSED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalState;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "CERTIFICATE_RENEWAL_STATE_UNSPECIFIED" => Ok(CertificateRenewalState::Unspecified),
                    "CERTIFICATE_RENEWAL_STATE_PENDING" => Ok(CertificateRenewalState::Pending),
                    "CERTIFICATE_RENEWAL_STATE_STAGED" => Ok(CertificateRenewalState::Staged),
                    "CERTIFICATE_RENEWAL_STATE_PARTIAL_INSTALL" => Ok(CertificateRenewalState::PartialInstall),
                    "CERTIFICATE_RENEWAL_STATE_COMPLETED" => Ok(CertificateRenewalState::Completed),
                    "CERTIFICATE_RENEWAL_STATE_CLOSED" => Ok(CertificateRenewalState::Closed),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for CertificateRenewalStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.operation.is_some() {
            len += 1;
        }
        if self.state != 0 {
            len += 1;
        }
        if self.close_reason != 0 {
            len += 1;
        }
        if !self.entries.is_empty() {
            len += 1;
        }
        if self.staged_at.is_some() {
            len += 1;
        }
        if self.completed_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.CertificateRenewalStatus", len)?;
        if let Some(v) = self.operation.as_ref() {
            struct_ser.serialize_field("operation", v)?;
        }
        if self.state != 0 {
            let v = CertificateRenewalState::try_from(self.state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.state)))?;
            struct_ser.serialize_field("state", &v)?;
        }
        if self.close_reason != 0 {
            let v = CertificateRenewalCloseReason::try_from(self.close_reason)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.close_reason)))?;
            struct_ser.serialize_field("close_reason", &v)?;
        }
        if !self.entries.is_empty() {
            struct_ser.serialize_field("entries", &self.entries)?;
        }
        if let Some(v) = self.staged_at.as_ref() {
            struct_ser.serialize_field("staged_at", v)?;
        }
        if let Some(v) = self.completed_at.as_ref() {
            struct_ser.serialize_field("completed_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CertificateRenewalStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "operation",
            "state",
            "close_reason",
            "closeReason",
            "entries",
            "staged_at",
            "stagedAt",
            "completed_at",
            "completedAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Operation,
            State,
            CloseReason,
            Entries,
            StagedAt,
            CompletedAt,
            UpdatedAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "operation" => Ok(GeneratedField::Operation),
                            "state" => Ok(GeneratedField::State),
                            "closeReason" | "close_reason" => Ok(GeneratedField::CloseReason),
                            "entries" => Ok(GeneratedField::Entries),
                            "stagedAt" | "staged_at" => Ok(GeneratedField::StagedAt),
                            "completedAt" | "completed_at" => Ok(GeneratedField::CompletedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CertificateRenewalStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.CertificateRenewalStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CertificateRenewalStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut operation__ = None;
                let mut state__ = None;
                let mut close_reason__ = None;
                let mut entries__ = None;
                let mut staged_at__ = None;
                let mut completed_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Operation => {
                            if operation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operation"));
                            }
                            operation__ = map_.next_value()?;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value::<CertificateRenewalState>()? as i32);
                        }
                        GeneratedField::CloseReason => {
                            if close_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("closeReason"));
                            }
                            close_reason__ = Some(map_.next_value::<CertificateRenewalCloseReason>()? as i32);
                        }
                        GeneratedField::Entries => {
                            if entries__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entries"));
                            }
                            entries__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StagedAt => {
                            if staged_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stagedAt"));
                            }
                            staged_at__ = map_.next_value()?;
                        }
                        GeneratedField::CompletedAt => {
                            if completed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("completedAt"));
                            }
                            completed_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CertificateRenewalStatus {
                    operation: operation__,
                    state: state__.unwrap_or_default(),
                    close_reason: close_reason__.unwrap_or_default(),
                    entries: entries__.unwrap_or_default(),
                    staged_at: staged_at__,
                    completed_at: completed_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.CertificateRenewalStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteCertificateRenewalRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.operation_id.is_empty() {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        if !self.entries.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.CompleteCertificateRenewalRequest", len)?;
        if !self.operation_id.is_empty() {
            struct_ser.serialize_field("operation_id", &self.operation_id)?;
        }
        if self.generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("generation", ToString::to_string(&self.generation).as_str())?;
        }
        if !self.entries.is_empty() {
            struct_ser.serialize_field("entries", &self.entries)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteCertificateRenewalRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "operation_id",
            "operationId",
            "generation",
            "entries",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            OperationId,
            Generation,
            Entries,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "operationId" | "operation_id" => Ok(GeneratedField::OperationId),
                            "generation" => Ok(GeneratedField::Generation),
                            "entries" => Ok(GeneratedField::Entries),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteCertificateRenewalRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.CompleteCertificateRenewalRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteCertificateRenewalRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut operation_id__ = None;
                let mut generation__ = None;
                let mut entries__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::OperationId => {
                            if operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operationId"));
                            }
                            operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Entries => {
                            if entries__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entries"));
                            }
                            entries__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteCertificateRenewalRequest {
                    operation_id: operation_id__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    entries: entries__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.CompleteCertificateRenewalRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteCertificateRenewalResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.status.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.CompleteCertificateRenewalResponse", len)?;
        if let Some(v) = self.status.as_ref() {
            struct_ser.serialize_field("status", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteCertificateRenewalResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "status",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Status,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "status" => Ok(GeneratedField::Status),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteCertificateRenewalResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.CompleteCertificateRenewalResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteCertificateRenewalResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut status__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteCertificateRenewalResponse {
                    status: status__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.CompleteCertificateRenewalResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetCertificateRenewalStatusRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.operation_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.GetCertificateRenewalStatusRequest", len)?;
        if !self.operation_id.is_empty() {
            struct_ser.serialize_field("operation_id", &self.operation_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetCertificateRenewalStatusRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "operation_id",
            "operationId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            OperationId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "operationId" | "operation_id" => Ok(GeneratedField::OperationId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetCertificateRenewalStatusRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.GetCertificateRenewalStatusRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetCertificateRenewalStatusRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut operation_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::OperationId => {
                            if operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operationId"));
                            }
                            operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(GetCertificateRenewalStatusRequest {
                    operation_id: operation_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.GetCertificateRenewalStatusRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetCertificateRenewalStatusResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.status.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.GetCertificateRenewalStatusResponse", len)?;
        if let Some(v) = self.status.as_ref() {
            struct_ser.serialize_field("status", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetCertificateRenewalStatusResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "status",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Status,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "status" => Ok(GeneratedField::Status),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetCertificateRenewalStatusResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.GetCertificateRenewalStatusResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetCertificateRenewalStatusResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut status__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(GetCertificateRenewalStatusResponse {
                    status: status__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.GetCertificateRenewalStatusResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PrepareCertificateRenewalRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.issuer.is_empty() {
            len += 1;
        }
        if !self.profiles.is_empty() {
            len += 1;
        }
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.supersede_generation != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.PrepareCertificateRenewalRequest", len)?;
        if !self.issuer.is_empty() {
            struct_ser.serialize_field("issuer", &self.issuer)?;
        }
        if !self.profiles.is_empty() {
            struct_ser.serialize_field("profiles", &self.profiles)?;
        }
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.supersede_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("supersede_generation", ToString::to_string(&self.supersede_generation).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PrepareCertificateRenewalRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "issuer",
            "profiles",
            "idempotency_key",
            "idempotencyKey",
            "supersede_generation",
            "supersedeGeneration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Issuer,
            Profiles,
            IdempotencyKey,
            SupersedeGeneration,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "issuer" => Ok(GeneratedField::Issuer),
                            "profiles" => Ok(GeneratedField::Profiles),
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "supersedeGeneration" | "supersede_generation" => Ok(GeneratedField::SupersedeGeneration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PrepareCertificateRenewalRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.PrepareCertificateRenewalRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PrepareCertificateRenewalRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut issuer__ = None;
                let mut profiles__ = None;
                let mut idempotency_key__ = None;
                let mut supersede_generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Issuer => {
                            if issuer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("issuer"));
                            }
                            issuer__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Profiles => {
                            if profiles__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profiles"));
                            }
                            profiles__ = Some(map_.next_value()?);
                        }
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SupersedeGeneration => {
                            if supersede_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("supersedeGeneration"));
                            }
                            supersede_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PrepareCertificateRenewalRequest {
                    issuer: issuer__.unwrap_or_default(),
                    profiles: profiles__.unwrap_or_default(),
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    supersede_generation: supersede_generation__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.PrepareCertificateRenewalRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PrepareCertificateRenewalResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.status.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.PrepareCertificateRenewalResponse", len)?;
        if let Some(v) = self.status.as_ref() {
            struct_ser.serialize_field("status", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PrepareCertificateRenewalResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "status",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Status,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "status" => Ok(GeneratedField::Status),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PrepareCertificateRenewalResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.PrepareCertificateRenewalResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PrepareCertificateRenewalResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut status__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PrepareCertificateRenewalResponse {
                    status: status__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.PrepareCertificateRenewalResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RetryCertificateRenewalInstallRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.operation_id.is_empty() {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.RetryCertificateRenewalInstallRequest", len)?;
        if !self.operation_id.is_empty() {
            struct_ser.serialize_field("operation_id", &self.operation_id)?;
        }
        if self.generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("generation", ToString::to_string(&self.generation).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RetryCertificateRenewalInstallRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "operation_id",
            "operationId",
            "generation",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            OperationId,
            Generation,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "operationId" | "operation_id" => Ok(GeneratedField::OperationId),
                            "generation" => Ok(GeneratedField::Generation),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RetryCertificateRenewalInstallRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.RetryCertificateRenewalInstallRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RetryCertificateRenewalInstallRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut operation_id__ = None;
                let mut generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::OperationId => {
                            if operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operationId"));
                            }
                            operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RetryCertificateRenewalInstallRequest {
                    operation_id: operation_id__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.RetryCertificateRenewalInstallRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RetryCertificateRenewalInstallResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.status.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.RetryCertificateRenewalInstallResponse", len)?;
        if let Some(v) = self.status.as_ref() {
            struct_ser.serialize_field("status", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RetryCertificateRenewalInstallResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "status",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Status,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "status" => Ok(GeneratedField::Status),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RetryCertificateRenewalInstallResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.RetryCertificateRenewalInstallResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RetryCertificateRenewalInstallResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut status__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RetryCertificateRenewalInstallResponse {
                    status: status__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.RetryCertificateRenewalInstallResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SignedCertificateRenewalEntry {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.entry_id.is_empty() {
            len += 1;
        }
        if !self.entry_digest.is_empty() {
            len += 1;
        }
        if !self.certificate_der.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.issuer.v1.SignedCertificateRenewalEntry", len)?;
        if !self.entry_id.is_empty() {
            struct_ser.serialize_field("entry_id", &self.entry_id)?;
        }
        if !self.entry_digest.is_empty() {
            struct_ser.serialize_field("entry_digest", &self.entry_digest)?;
        }
        if !self.certificate_der.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("certificate_der", pbjson::private::base64::encode(&self.certificate_der).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SignedCertificateRenewalEntry {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "entry_id",
            "entryId",
            "entry_digest",
            "entryDigest",
            "certificate_der",
            "certificateDer",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EntryId,
            EntryDigest,
            CertificateDer,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "entryId" | "entry_id" => Ok(GeneratedField::EntryId),
                            "entryDigest" | "entry_digest" => Ok(GeneratedField::EntryDigest),
                            "certificateDer" | "certificate_der" => Ok(GeneratedField::CertificateDer),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SignedCertificateRenewalEntry;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.issuer.v1.SignedCertificateRenewalEntry")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SignedCertificateRenewalEntry, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut entry_id__ = None;
                let mut entry_digest__ = None;
                let mut certificate_der__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EntryId => {
                            if entry_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryId"));
                            }
                            entry_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EntryDigest => {
                            if entry_digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryDigest"));
                            }
                            entry_digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CertificateDer => {
                            if certificate_der__.is_some() {
                                return Err(serde::de::Error::duplicate_field("certificateDer"));
                            }
                            certificate_der__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SignedCertificateRenewalEntry {
                    entry_id: entry_id__.unwrap_or_default(),
                    entry_digest: entry_digest__.unwrap_or_default(),
                    certificate_der: certificate_der__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.issuer.v1.SignedCertificateRenewalEntry", FIELDS, GeneratedVisitor)
    }
}
