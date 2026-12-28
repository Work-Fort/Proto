// @generated
impl serde::Serialize for BeginEnrollmentRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.provider != 0 {
            len += 1;
        }
        if !self.provider_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.BeginEnrollmentRequest", len)?;
        if self.provider != 0 {
            let v = PushProvider::try_from(self.provider)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.provider)))?;
            struct_ser.serialize_field("provider", &v)?;
        }
        if !self.provider_token.is_empty() {
            struct_ser.serialize_field("provider_token", &self.provider_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for BeginEnrollmentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "provider_token",
            "providerToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            ProviderToken,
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
                            "provider" => Ok(GeneratedField::Provider),
                            "providerToken" | "provider_token" => Ok(GeneratedField::ProviderToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = BeginEnrollmentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.BeginEnrollmentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<BeginEnrollmentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut provider_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value::<PushProvider>()? as i32);
                        }
                        GeneratedField::ProviderToken => {
                            if provider_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("providerToken"));
                            }
                            provider_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(BeginEnrollmentRequest {
                    provider: provider__.unwrap_or_default(),
                    provider_token: provider_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.BeginEnrollmentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for BeginEnrollmentResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.pending_handle.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.BeginEnrollmentResponse", len)?;
        if !self.pending_handle.is_empty() {
            struct_ser.serialize_field("pending_handle", &self.pending_handle)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for BeginEnrollmentResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "pending_handle",
            "pendingHandle",
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            PendingHandle,
            ExpiresAt,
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
                            "pendingHandle" | "pending_handle" => Ok(GeneratedField::PendingHandle),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = BeginEnrollmentResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.BeginEnrollmentResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<BeginEnrollmentResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut pending_handle__ = None;
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::PendingHandle => {
                            if pending_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pendingHandle"));
                            }
                            pending_handle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(BeginEnrollmentResponse {
                    pending_handle: pending_handle__.unwrap_or_default(),
                    expires_at: expires_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.BeginEnrollmentResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for BeginTokenRotationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.provider_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.BeginTokenRotationRequest", len)?;
        if !self.provider_token.is_empty() {
            struct_ser.serialize_field("provider_token", &self.provider_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for BeginTokenRotationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider_token",
            "providerToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProviderToken,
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
                            "providerToken" | "provider_token" => Ok(GeneratedField::ProviderToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = BeginTokenRotationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.BeginTokenRotationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<BeginTokenRotationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ProviderToken => {
                            if provider_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("providerToken"));
                            }
                            provider_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(BeginTokenRotationRequest {
                    provider_token: provider_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.BeginTokenRotationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for BeginTokenRotationResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.pending_handle.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.BeginTokenRotationResponse", len)?;
        if !self.pending_handle.is_empty() {
            struct_ser.serialize_field("pending_handle", &self.pending_handle)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for BeginTokenRotationResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "pending_handle",
            "pendingHandle",
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            PendingHandle,
            ExpiresAt,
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
                            "pendingHandle" | "pending_handle" => Ok(GeneratedField::PendingHandle),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = BeginTokenRotationResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.BeginTokenRotationResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<BeginTokenRotationResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut pending_handle__ = None;
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::PendingHandle => {
                            if pending_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pendingHandle"));
                            }
                            pending_handle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(BeginTokenRotationResponse {
                    pending_handle: pending_handle__.unwrap_or_default(),
                    expires_at: expires_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.BeginTokenRotationResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ChallengeEnvelope {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.v != 0 {
            len += 1;
        }
        if !self.challenge.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.ChallengeEnvelope", len)?;
        if self.v != 0 {
            struct_ser.serialize_field("v", &self.v)?;
        }
        if !self.challenge.is_empty() {
            struct_ser.serialize_field("challenge", &self.challenge)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ChallengeEnvelope {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "v",
            "challenge",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            V,
            Challenge,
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
                            "v" => Ok(GeneratedField::V),
                            "challenge" => Ok(GeneratedField::Challenge),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ChallengeEnvelope;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.ChallengeEnvelope")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ChallengeEnvelope, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut v__ = None;
                let mut challenge__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::V => {
                            if v__.is_some() {
                                return Err(serde::de::Error::duplicate_field("v"));
                            }
                            v__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Challenge => {
                            if challenge__.is_some() {
                                return Err(serde::de::Error::duplicate_field("challenge"));
                            }
                            challenge__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ChallengeEnvelope {
                    v: v__.unwrap_or_default(),
                    challenge: challenge__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.ChallengeEnvelope", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteEnrollmentRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.pending_handle.is_empty() {
            len += 1;
        }
        if !self.challenge.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.CompleteEnrollmentRequest", len)?;
        if !self.pending_handle.is_empty() {
            struct_ser.serialize_field("pending_handle", &self.pending_handle)?;
        }
        if !self.challenge.is_empty() {
            struct_ser.serialize_field("challenge", &self.challenge)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteEnrollmentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "pending_handle",
            "pendingHandle",
            "challenge",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            PendingHandle,
            Challenge,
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
                            "pendingHandle" | "pending_handle" => Ok(GeneratedField::PendingHandle),
                            "challenge" => Ok(GeneratedField::Challenge),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteEnrollmentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.CompleteEnrollmentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteEnrollmentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut pending_handle__ = None;
                let mut challenge__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::PendingHandle => {
                            if pending_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pendingHandle"));
                            }
                            pending_handle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Challenge => {
                            if challenge__.is_some() {
                                return Err(serde::de::Error::duplicate_field("challenge"));
                            }
                            challenge__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteEnrollmentRequest {
                    pending_handle: pending_handle__.unwrap_or_default(),
                    challenge: challenge__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.CompleteEnrollmentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteEnrollmentResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.device_credential.is_empty() {
            len += 1;
        }
        if !self.device_id.is_empty() {
            len += 1;
        }
        if self.provider_generation != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.CompleteEnrollmentResponse", len)?;
        if !self.device_credential.is_empty() {
            struct_ser.serialize_field("device_credential", &self.device_credential)?;
        }
        if !self.device_id.is_empty() {
            struct_ser.serialize_field("device_id", &self.device_id)?;
        }
        if self.provider_generation != 0 {
            struct_ser.serialize_field("provider_generation", &self.provider_generation)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteEnrollmentResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "device_credential",
            "deviceCredential",
            "device_id",
            "deviceId",
            "provider_generation",
            "providerGeneration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            DeviceCredential,
            DeviceId,
            ProviderGeneration,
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
                            "deviceCredential" | "device_credential" => Ok(GeneratedField::DeviceCredential),
                            "deviceId" | "device_id" => Ok(GeneratedField::DeviceId),
                            "providerGeneration" | "provider_generation" => Ok(GeneratedField::ProviderGeneration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteEnrollmentResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.CompleteEnrollmentResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteEnrollmentResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut device_credential__ = None;
                let mut device_id__ = None;
                let mut provider_generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::DeviceCredential => {
                            if device_credential__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deviceCredential"));
                            }
                            device_credential__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DeviceId => {
                            if device_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deviceId"));
                            }
                            device_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProviderGeneration => {
                            if provider_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("providerGeneration"));
                            }
                            provider_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteEnrollmentResponse {
                    device_credential: device_credential__.unwrap_or_default(),
                    device_id: device_id__.unwrap_or_default(),
                    provider_generation: provider_generation__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.CompleteEnrollmentResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteTokenRotationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.pending_handle.is_empty() {
            len += 1;
        }
        if !self.challenge.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.CompleteTokenRotationRequest", len)?;
        if !self.pending_handle.is_empty() {
            struct_ser.serialize_field("pending_handle", &self.pending_handle)?;
        }
        if !self.challenge.is_empty() {
            struct_ser.serialize_field("challenge", &self.challenge)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteTokenRotationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "pending_handle",
            "pendingHandle",
            "challenge",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            PendingHandle,
            Challenge,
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
                            "pendingHandle" | "pending_handle" => Ok(GeneratedField::PendingHandle),
                            "challenge" => Ok(GeneratedField::Challenge),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteTokenRotationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.CompleteTokenRotationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteTokenRotationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut pending_handle__ = None;
                let mut challenge__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::PendingHandle => {
                            if pending_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pendingHandle"));
                            }
                            pending_handle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Challenge => {
                            if challenge__.is_some() {
                                return Err(serde::de::Error::duplicate_field("challenge"));
                            }
                            challenge__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteTokenRotationRequest {
                    pending_handle: pending_handle__.unwrap_or_default(),
                    challenge: challenge__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.CompleteTokenRotationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteTokenRotationResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.provider_generation != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.CompleteTokenRotationResponse", len)?;
        if self.provider_generation != 0 {
            struct_ser.serialize_field("provider_generation", &self.provider_generation)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteTokenRotationResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider_generation",
            "providerGeneration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProviderGeneration,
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
                            "providerGeneration" | "provider_generation" => Ok(GeneratedField::ProviderGeneration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteTokenRotationResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.CompleteTokenRotationResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteTokenRotationResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider_generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ProviderGeneration => {
                            if provider_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("providerGeneration"));
                            }
                            provider_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteTokenRotationResponse {
                    provider_generation: provider_generation__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.CompleteTokenRotationResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateRegistrationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.sender_public_key_jwk.is_some() {
            len += 1;
        }
        if self.ttl_seconds.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.CreateRegistrationRequest", len)?;
        if let Some(v) = self.sender_public_key_jwk.as_ref() {
            struct_ser.serialize_field("sender_public_key_jwk", v)?;
        }
        if let Some(v) = self.ttl_seconds.as_ref() {
            struct_ser.serialize_field("ttl_seconds", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateRegistrationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sender_public_key_jwk",
            "senderPublicKeyJwk",
            "ttl_seconds",
            "ttlSeconds",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SenderPublicKeyJwk,
            TtlSeconds,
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
                            "senderPublicKeyJwk" | "sender_public_key_jwk" => Ok(GeneratedField::SenderPublicKeyJwk),
                            "ttlSeconds" | "ttl_seconds" => Ok(GeneratedField::TtlSeconds),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateRegistrationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.CreateRegistrationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateRegistrationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut sender_public_key_jwk__ = None;
                let mut ttl_seconds__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SenderPublicKeyJwk => {
                            if sender_public_key_jwk__.is_some() {
                                return Err(serde::de::Error::duplicate_field("senderPublicKeyJwk"));
                            }
                            sender_public_key_jwk__ = map_.next_value()?;
                        }
                        GeneratedField::TtlSeconds => {
                            if ttl_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ttlSeconds"));
                            }
                            ttl_seconds__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateRegistrationRequest {
                    sender_public_key_jwk: sender_public_key_jwk__,
                    ttl_seconds: ttl_seconds__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.CreateRegistrationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateRegistrationResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.registration_id.is_empty() {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        if !self.wake_token.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.CreateRegistrationResponse", len)?;
        if !self.registration_id.is_empty() {
            struct_ser.serialize_field("registration_id", &self.registration_id)?;
        }
        if self.generation != 0 {
            struct_ser.serialize_field("generation", &self.generation)?;
        }
        if !self.wake_token.is_empty() {
            struct_ser.serialize_field("wake_token", &self.wake_token)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateRegistrationResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "registration_id",
            "registrationId",
            "generation",
            "wake_token",
            "wakeToken",
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            RegistrationId,
            Generation,
            WakeToken,
            ExpiresAt,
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
                            "registrationId" | "registration_id" => Ok(GeneratedField::RegistrationId),
                            "generation" => Ok(GeneratedField::Generation),
                            "wakeToken" | "wake_token" => Ok(GeneratedField::WakeToken),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateRegistrationResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.CreateRegistrationResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateRegistrationResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut registration_id__ = None;
                let mut generation__ = None;
                let mut wake_token__ = None;
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::RegistrationId => {
                            if registration_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("registrationId"));
                            }
                            registration_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::WakeToken => {
                            if wake_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("wakeToken"));
                            }
                            wake_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateRegistrationResponse {
                    registration_id: registration_id__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    wake_token: wake_token__.unwrap_or_default(),
                    expires_at: expires_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.CreateRegistrationResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PushProvider {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "PUSH_PROVIDER_UNSPECIFIED",
            Self::Fcm => "PUSH_PROVIDER_FCM",
            Self::Apns => "PUSH_PROVIDER_APNS",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for PushProvider {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "PUSH_PROVIDER_UNSPECIFIED",
            "PUSH_PROVIDER_FCM",
            "PUSH_PROVIDER_APNS",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PushProvider;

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
                    "PUSH_PROVIDER_UNSPECIFIED" => Ok(PushProvider::Unspecified),
                    "PUSH_PROVIDER_FCM" => Ok(PushProvider::Fcm),
                    "PUSH_PROVIDER_APNS" => Ok(PushProvider::Apns),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for RevokeDeviceRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let len = 0;
        let struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.RevokeDeviceRequest", len)?;
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RevokeDeviceRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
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
                            Ok(GeneratedField::__SkipField__)
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RevokeDeviceRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.RevokeDeviceRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RevokeDeviceRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                while map_.next_key::<GeneratedField>()?.is_some() {
                    let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                }
                Ok(RevokeDeviceRequest {
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.RevokeDeviceRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RevokeRegistrationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.registration_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.RevokeRegistrationRequest", len)?;
        if !self.registration_id.is_empty() {
            struct_ser.serialize_field("registration_id", &self.registration_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RevokeRegistrationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "registration_id",
            "registrationId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            RegistrationId,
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
                            "registrationId" | "registration_id" => Ok(GeneratedField::RegistrationId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RevokeRegistrationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.RevokeRegistrationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RevokeRegistrationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut registration_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::RegistrationId => {
                            if registration_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("registrationId"));
                            }
                            registration_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RevokeRegistrationRequest {
                    registration_id: registration_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.RevokeRegistrationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WakeEnvelope {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.v != 0 {
            len += 1;
        }
        if !self.route.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.WakeEnvelope", len)?;
        if self.v != 0 {
            struct_ser.serialize_field("v", &self.v)?;
        }
        if !self.route.is_empty() {
            struct_ser.serialize_field("route", &self.route)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WakeEnvelope {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "v",
            "route",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            V,
            Route,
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
                            "v" => Ok(GeneratedField::V),
                            "route" => Ok(GeneratedField::Route),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WakeEnvelope;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.WakeEnvelope")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WakeEnvelope, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut v__ = None;
                let mut route__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::V => {
                            if v__.is_some() {
                                return Err(serde::de::Error::duplicate_field("v"));
                            }
                            v__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Route => {
                            if route__.is_some() {
                                return Err(serde::de::Error::duplicate_field("route"));
                            }
                            route__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WakeEnvelope {
                    v: v__.unwrap_or_default(),
                    route: route__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.WakeEnvelope", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WakeRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.urgency.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.pushrelay.v1.WakeRequest", len)?;
        if let Some(v) = self.urgency.as_ref() {
            let v = WakeUrgency::try_from(*v)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", *v)))?;
            struct_ser.serialize_field("urgency", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WakeRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "urgency",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Urgency,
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
                            "urgency" => Ok(GeneratedField::Urgency),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WakeRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.pushrelay.v1.WakeRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WakeRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut urgency__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Urgency => {
                            if urgency__.is_some() {
                                return Err(serde::de::Error::duplicate_field("urgency"));
                            }
                            urgency__ = map_.next_value::<::std::option::Option<WakeUrgency>>()?.map(|x| x as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WakeRequest {
                    urgency: urgency__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.pushrelay.v1.WakeRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WakeUrgency {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "WAKE_URGENCY_UNSPECIFIED",
            Self::Normal => "WAKE_URGENCY_NORMAL",
            Self::High => "WAKE_URGENCY_HIGH",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for WakeUrgency {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "WAKE_URGENCY_UNSPECIFIED",
            "WAKE_URGENCY_NORMAL",
            "WAKE_URGENCY_HIGH",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WakeUrgency;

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
                    "WAKE_URGENCY_UNSPECIFIED" => Ok(WakeUrgency::Unspecified),
                    "WAKE_URGENCY_NORMAL" => Ok(WakeUrgency::Normal),
                    "WAKE_URGENCY_HIGH" => Ok(WakeUrgency::High),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
