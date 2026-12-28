// @generated
impl serde::Serialize for CatalogSourceRef {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.catalog_id.is_empty() {
            len += 1;
        }
        if !self.entry_id.is_empty() {
            len += 1;
        }
        if !self.entry_version.is_empty() {
            len += 1;
        }
        if !self.entry_digest.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.CatalogSourceRef", len)?;
        if !self.catalog_id.is_empty() {
            struct_ser.serialize_field("catalog_id", &self.catalog_id)?;
        }
        if !self.entry_id.is_empty() {
            struct_ser.serialize_field("entry_id", &self.entry_id)?;
        }
        if !self.entry_version.is_empty() {
            struct_ser.serialize_field("entry_version", &self.entry_version)?;
        }
        if !self.entry_digest.is_empty() {
            struct_ser.serialize_field("entry_digest", &self.entry_digest)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CatalogSourceRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "catalog_id",
            "catalogId",
            "entry_id",
            "entryId",
            "entry_version",
            "entryVersion",
            "entry_digest",
            "entryDigest",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CatalogId,
            EntryId,
            EntryVersion,
            EntryDigest,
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
                            "catalogId" | "catalog_id" => Ok(GeneratedField::CatalogId),
                            "entryId" | "entry_id" => Ok(GeneratedField::EntryId),
                            "entryVersion" | "entry_version" => Ok(GeneratedField::EntryVersion),
                            "entryDigest" | "entry_digest" => Ok(GeneratedField::EntryDigest),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CatalogSourceRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.CatalogSourceRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CatalogSourceRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut catalog_id__ = None;
                let mut entry_id__ = None;
                let mut entry_version__ = None;
                let mut entry_digest__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CatalogId => {
                            if catalog_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("catalogId"));
                            }
                            catalog_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EntryId => {
                            if entry_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryId"));
                            }
                            entry_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EntryVersion => {
                            if entry_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryVersion"));
                            }
                            entry_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EntryDigest => {
                            if entry_digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryDigest"));
                            }
                            entry_digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CatalogSourceRef {
                    catalog_id: catalog_id__.unwrap_or_default(),
                    entry_id: entry_id__.unwrap_or_default(),
                    entry_version: entry_version__.unwrap_or_default(),
                    entry_digest: entry_digest__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.CatalogSourceRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ComponentHealth {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "COMPONENT_HEALTH_UNSPECIFIED",
            Self::Starting => "COMPONENT_HEALTH_STARTING",
            Self::Healthy => "COMPONENT_HEALTH_HEALTHY",
            Self::Unhealthy => "COMPONENT_HEALTH_UNHEALTHY",
            Self::Draining => "COMPONENT_HEALTH_DRAINING",
            Self::Stopped => "COMPONENT_HEALTH_STOPPED",
            Self::Unknown => "COMPONENT_HEALTH_UNKNOWN",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ComponentHealth {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "COMPONENT_HEALTH_UNSPECIFIED",
            "COMPONENT_HEALTH_STARTING",
            "COMPONENT_HEALTH_HEALTHY",
            "COMPONENT_HEALTH_UNHEALTHY",
            "COMPONENT_HEALTH_DRAINING",
            "COMPONENT_HEALTH_STOPPED",
            "COMPONENT_HEALTH_UNKNOWN",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ComponentHealth;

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
                    "COMPONENT_HEALTH_UNSPECIFIED" => Ok(ComponentHealth::Unspecified),
                    "COMPONENT_HEALTH_STARTING" => Ok(ComponentHealth::Starting),
                    "COMPONENT_HEALTH_HEALTHY" => Ok(ComponentHealth::Healthy),
                    "COMPONENT_HEALTH_UNHEALTHY" => Ok(ComponentHealth::Unhealthy),
                    "COMPONENT_HEALTH_DRAINING" => Ok(ComponentHealth::Draining),
                    "COMPONENT_HEALTH_STOPPED" => Ok(ComponentHealth::Stopped),
                    "COMPONENT_HEALTH_UNKNOWN" => Ok(ComponentHealth::Unknown),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ComponentPort {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if self.port != 0 {
            len += 1;
        }
        if self.protocol != 0 {
            len += 1;
        }
        if self.publishable {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ComponentPort", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.port != 0 {
            struct_ser.serialize_field("port", &self.port)?;
        }
        if self.protocol != 0 {
            let v = PortProtocol::try_from(self.protocol)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.protocol)))?;
            struct_ser.serialize_field("protocol", &v)?;
        }
        if self.publishable {
            struct_ser.serialize_field("publishable", &self.publishable)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ComponentPort {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "port",
            "protocol",
            "publishable",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Port,
            Protocol,
            Publishable,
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
                            "name" => Ok(GeneratedField::Name),
                            "port" => Ok(GeneratedField::Port),
                            "protocol" => Ok(GeneratedField::Protocol),
                            "publishable" => Ok(GeneratedField::Publishable),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ComponentPort;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ComponentPort")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ComponentPort, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut port__ = None;
                let mut protocol__ = None;
                let mut publishable__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Port => {
                            if port__.is_some() {
                                return Err(serde::de::Error::duplicate_field("port"));
                            }
                            port__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Protocol => {
                            if protocol__.is_some() {
                                return Err(serde::de::Error::duplicate_field("protocol"));
                            }
                            protocol__ = Some(map_.next_value::<PortProtocol>()? as i32);
                        }
                        GeneratedField::Publishable => {
                            if publishable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("publishable"));
                            }
                            publishable__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ComponentPort {
                    name: name__.unwrap_or_default(),
                    port: port__.unwrap_or_default(),
                    protocol: protocol__.unwrap_or_default(),
                    publishable: publishable__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ComponentPort", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ComponentRole {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "COMPONENT_ROLE_UNSPECIFIED",
            Self::Front => "COMPONENT_ROLE_FRONT",
            Self::Backend => "COMPONENT_ROLE_BACKEND",
            Self::Worker => "COMPONENT_ROLE_WORKER",
            Self::Sidecar => "COMPONENT_ROLE_SIDECAR",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ComponentRole {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "COMPONENT_ROLE_UNSPECIFIED",
            "COMPONENT_ROLE_FRONT",
            "COMPONENT_ROLE_BACKEND",
            "COMPONENT_ROLE_WORKER",
            "COMPONENT_ROLE_SIDECAR",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ComponentRole;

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
                    "COMPONENT_ROLE_UNSPECIFIED" => Ok(ComponentRole::Unspecified),
                    "COMPONENT_ROLE_FRONT" => Ok(ComponentRole::Front),
                    "COMPONENT_ROLE_BACKEND" => Ok(ComponentRole::Backend),
                    "COMPONENT_ROLE_WORKER" => Ok(ComponentRole::Worker),
                    "COMPONENT_ROLE_SIDECAR" => Ok(ComponentRole::Sidecar),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ComponentSpec {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if self.role != 0 {
            len += 1;
        }
        if self.image.is_some() {
            len += 1;
        }
        if !self.ports.is_empty() {
            len += 1;
        }
        if self.readiness.is_some() {
            len += 1;
        }
        if self.resources.is_some() {
            len += 1;
        }
        if !self.env.is_empty() {
            len += 1;
        }
        if !self.secret_files.is_empty() {
            len += 1;
        }
        if self.drain_timeout_sec != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ComponentSpec", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.role != 0 {
            let v = ComponentRole::try_from(self.role)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.role)))?;
            struct_ser.serialize_field("role", &v)?;
        }
        if let Some(v) = self.image.as_ref() {
            struct_ser.serialize_field("image", v)?;
        }
        if !self.ports.is_empty() {
            struct_ser.serialize_field("ports", &self.ports)?;
        }
        if let Some(v) = self.readiness.as_ref() {
            struct_ser.serialize_field("readiness", v)?;
        }
        if let Some(v) = self.resources.as_ref() {
            struct_ser.serialize_field("resources", v)?;
        }
        if !self.env.is_empty() {
            struct_ser.serialize_field("env", &self.env)?;
        }
        if !self.secret_files.is_empty() {
            struct_ser.serialize_field("secret_files", &self.secret_files)?;
        }
        if self.drain_timeout_sec != 0 {
            struct_ser.serialize_field("drain_timeout_sec", &self.drain_timeout_sec)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ComponentSpec {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "role",
            "image",
            "ports",
            "readiness",
            "resources",
            "env",
            "secret_files",
            "secretFiles",
            "drain_timeout_sec",
            "drainTimeoutSec",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Role,
            Image,
            Ports,
            Readiness,
            Resources,
            Env,
            SecretFiles,
            DrainTimeoutSec,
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
                            "name" => Ok(GeneratedField::Name),
                            "role" => Ok(GeneratedField::Role),
                            "image" => Ok(GeneratedField::Image),
                            "ports" => Ok(GeneratedField::Ports),
                            "readiness" => Ok(GeneratedField::Readiness),
                            "resources" => Ok(GeneratedField::Resources),
                            "env" => Ok(GeneratedField::Env),
                            "secretFiles" | "secret_files" => Ok(GeneratedField::SecretFiles),
                            "drainTimeoutSec" | "drain_timeout_sec" => Ok(GeneratedField::DrainTimeoutSec),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ComponentSpec;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ComponentSpec")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ComponentSpec, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut role__ = None;
                let mut image__ = None;
                let mut ports__ = None;
                let mut readiness__ = None;
                let mut resources__ = None;
                let mut env__ = None;
                let mut secret_files__ = None;
                let mut drain_timeout_sec__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Role => {
                            if role__.is_some() {
                                return Err(serde::de::Error::duplicate_field("role"));
                            }
                            role__ = Some(map_.next_value::<ComponentRole>()? as i32);
                        }
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = map_.next_value()?;
                        }
                        GeneratedField::Ports => {
                            if ports__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ports"));
                            }
                            ports__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Readiness => {
                            if readiness__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readiness"));
                            }
                            readiness__ = map_.next_value()?;
                        }
                        GeneratedField::Resources => {
                            if resources__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resources"));
                            }
                            resources__ = map_.next_value()?;
                        }
                        GeneratedField::Env => {
                            if env__.is_some() {
                                return Err(serde::de::Error::duplicate_field("env"));
                            }
                            env__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::SecretFiles => {
                            if secret_files__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretFiles"));
                            }
                            secret_files__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DrainTimeoutSec => {
                            if drain_timeout_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drainTimeoutSec"));
                            }
                            drain_timeout_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ComponentSpec {
                    name: name__.unwrap_or_default(),
                    role: role__.unwrap_or_default(),
                    image: image__,
                    ports: ports__.unwrap_or_default(),
                    readiness: readiness__,
                    resources: resources__,
                    env: env__.unwrap_or_default(),
                    secret_files: secret_files__.unwrap_or_default(),
                    drain_timeout_sec: drain_timeout_sec__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ComponentSpec", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ComponentStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.revision_id.is_empty() {
            len += 1;
        }
        if self.health != 0 {
            len += 1;
        }
        if self.secrets_missing {
            len += 1;
        }
        if self.restarts != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ComponentStatus", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.revision_id.is_empty() {
            struct_ser.serialize_field("revision_id", &self.revision_id)?;
        }
        if self.health != 0 {
            let v = ComponentHealth::try_from(self.health)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.health)))?;
            struct_ser.serialize_field("health", &v)?;
        }
        if self.secrets_missing {
            struct_ser.serialize_field("secrets_missing", &self.secrets_missing)?;
        }
        if self.restarts != 0 {
            struct_ser.serialize_field("restarts", &self.restarts)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ComponentStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "revision_id",
            "revisionId",
            "health",
            "secrets_missing",
            "secretsMissing",
            "restarts",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            RevisionId,
            Health,
            SecretsMissing,
            Restarts,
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
                            "name" => Ok(GeneratedField::Name),
                            "revisionId" | "revision_id" => Ok(GeneratedField::RevisionId),
                            "health" => Ok(GeneratedField::Health),
                            "secretsMissing" | "secrets_missing" => Ok(GeneratedField::SecretsMissing),
                            "restarts" => Ok(GeneratedField::Restarts),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ComponentStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ComponentStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ComponentStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut revision_id__ = None;
                let mut health__ = None;
                let mut secrets_missing__ = None;
                let mut restarts__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RevisionId => {
                            if revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revisionId"));
                            }
                            revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Health => {
                            if health__.is_some() {
                                return Err(serde::de::Error::duplicate_field("health"));
                            }
                            health__ = Some(map_.next_value::<ComponentHealth>()? as i32);
                        }
                        GeneratedField::SecretsMissing => {
                            if secrets_missing__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretsMissing"));
                            }
                            secrets_missing__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Restarts => {
                            if restarts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restarts"));
                            }
                            restarts__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ComponentStatus {
                    name: name__.unwrap_or_default(),
                    revision_id: revision_id__.unwrap_or_default(),
                    health: health__.unwrap_or_default(),
                    secrets_missing: secrets_missing__.unwrap_or_default(),
                    restarts: restarts__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ComponentStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateDatabaseBackupRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.expected_generation != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.CreateDatabaseBackupRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.expected_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_generation", ToString::to_string(&self.expected_generation).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateDatabaseBackupRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "expected_generation",
            "expectedGeneration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            ExpectedGeneration,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "expectedGeneration" | "expected_generation" => Ok(GeneratedField::ExpectedGeneration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateDatabaseBackupRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.CreateDatabaseBackupRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateDatabaseBackupRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut expected_generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedGeneration => {
                            if expected_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedGeneration"));
                            }
                            expected_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateDatabaseBackupRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    expected_generation: expected_generation__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.CreateDatabaseBackupRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateInstallationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if !self.slug.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        if self.release.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.CreateInstallationRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if !self.slug.is_empty() {
            struct_ser.serialize_field("slug", &self.slug)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if let Some(v) = self.release.as_ref() {
            struct_ser.serialize_field("release", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateInstallationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "slug",
            "display_name",
            "displayName",
            "release",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            Slug,
            DisplayName,
            Release,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "slug" => Ok(GeneratedField::Slug),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "release" => Ok(GeneratedField::Release),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateInstallationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.CreateInstallationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateInstallationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut slug__ = None;
                let mut display_name__ = None;
                let mut release__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Slug => {
                            if slug__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slug"));
                            }
                            slug__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Release => {
                            if release__.is_some() {
                                return Err(serde::de::Error::duplicate_field("release"));
                            }
                            release__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateInstallationRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    slug: slug__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    release: release__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.CreateInstallationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DatabaseBackup {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.backup_id.is_empty() {
            len += 1;
        }
        if !self.database_id.is_empty() {
            len += 1;
        }
        if !self.installation_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if self.state != 0 {
            len += 1;
        }
        if !self.engine_version.is_empty() {
            len += 1;
        }
        if !self.revision_id.is_empty() {
            len += 1;
        }
        if !self.schema_version.is_empty() {
            len += 1;
        }
        if self.size_bytes != 0 {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if !self.operation_id.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.completed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.DatabaseBackup", len)?;
        if !self.backup_id.is_empty() {
            struct_ser.serialize_field("backup_id", &self.backup_id)?;
        }
        if !self.database_id.is_empty() {
            struct_ser.serialize_field("database_id", &self.database_id)?;
        }
        if !self.installation_id.is_empty() {
            struct_ser.serialize_field("installation_id", &self.installation_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if self.state != 0 {
            let v = DatabaseBackupState::try_from(self.state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.state)))?;
            struct_ser.serialize_field("state", &v)?;
        }
        if !self.engine_version.is_empty() {
            struct_ser.serialize_field("engine_version", &self.engine_version)?;
        }
        if !self.revision_id.is_empty() {
            struct_ser.serialize_field("revision_id", &self.revision_id)?;
        }
        if !self.schema_version.is_empty() {
            struct_ser.serialize_field("schema_version", &self.schema_version)?;
        }
        if self.size_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size_bytes", ToString::to_string(&self.size_bytes).as_str())?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if !self.operation_id.is_empty() {
            struct_ser.serialize_field("operation_id", &self.operation_id)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.completed_at.as_ref() {
            struct_ser.serialize_field("completed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DatabaseBackup {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "backup_id",
            "backupId",
            "database_id",
            "databaseId",
            "installation_id",
            "installationId",
            "project_id",
            "projectId",
            "state",
            "engine_version",
            "engineVersion",
            "revision_id",
            "revisionId",
            "schema_version",
            "schemaVersion",
            "size_bytes",
            "sizeBytes",
            "digest",
            "operation_id",
            "operationId",
            "created_at",
            "createdAt",
            "completed_at",
            "completedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            BackupId,
            DatabaseId,
            InstallationId,
            ProjectId,
            State,
            EngineVersion,
            RevisionId,
            SchemaVersion,
            SizeBytes,
            Digest,
            OperationId,
            CreatedAt,
            CompletedAt,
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
                            "backupId" | "backup_id" => Ok(GeneratedField::BackupId),
                            "databaseId" | "database_id" => Ok(GeneratedField::DatabaseId),
                            "installationId" | "installation_id" => Ok(GeneratedField::InstallationId),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "state" => Ok(GeneratedField::State),
                            "engineVersion" | "engine_version" => Ok(GeneratedField::EngineVersion),
                            "revisionId" | "revision_id" => Ok(GeneratedField::RevisionId),
                            "schemaVersion" | "schema_version" => Ok(GeneratedField::SchemaVersion),
                            "sizeBytes" | "size_bytes" => Ok(GeneratedField::SizeBytes),
                            "digest" => Ok(GeneratedField::Digest),
                            "operationId" | "operation_id" => Ok(GeneratedField::OperationId),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "completedAt" | "completed_at" => Ok(GeneratedField::CompletedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DatabaseBackup;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.DatabaseBackup")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DatabaseBackup, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut backup_id__ = None;
                let mut database_id__ = None;
                let mut installation_id__ = None;
                let mut project_id__ = None;
                let mut state__ = None;
                let mut engine_version__ = None;
                let mut revision_id__ = None;
                let mut schema_version__ = None;
                let mut size_bytes__ = None;
                let mut digest__ = None;
                let mut operation_id__ = None;
                let mut created_at__ = None;
                let mut completed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::BackupId => {
                            if backup_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backupId"));
                            }
                            backup_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DatabaseId => {
                            if database_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("databaseId"));
                            }
                            database_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstallationId => {
                            if installation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installationId"));
                            }
                            installation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value::<DatabaseBackupState>()? as i32);
                        }
                        GeneratedField::EngineVersion => {
                            if engine_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("engineVersion"));
                            }
                            engine_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RevisionId => {
                            if revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revisionId"));
                            }
                            revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SchemaVersion => {
                            if schema_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("schemaVersion"));
                            }
                            schema_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SizeBytes => {
                            if size_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sizeBytes"));
                            }
                            size_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OperationId => {
                            if operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operationId"));
                            }
                            operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::CompletedAt => {
                            if completed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("completedAt"));
                            }
                            completed_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DatabaseBackup {
                    backup_id: backup_id__.unwrap_or_default(),
                    database_id: database_id__.unwrap_or_default(),
                    installation_id: installation_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    engine_version: engine_version__.unwrap_or_default(),
                    revision_id: revision_id__.unwrap_or_default(),
                    schema_version: schema_version__.unwrap_or_default(),
                    size_bytes: size_bytes__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    operation_id: operation_id__.unwrap_or_default(),
                    created_at: created_at__,
                    completed_at: completed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.DatabaseBackup", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DatabaseBackupPolicy {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.interval_hours != 0 {
            len += 1;
        }
        if self.keep_count != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.DatabaseBackupPolicy", len)?;
        if self.interval_hours != 0 {
            struct_ser.serialize_field("interval_hours", &self.interval_hours)?;
        }
        if self.keep_count != 0 {
            struct_ser.serialize_field("keep_count", &self.keep_count)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DatabaseBackupPolicy {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "interval_hours",
            "intervalHours",
            "keep_count",
            "keepCount",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IntervalHours,
            KeepCount,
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
                            "intervalHours" | "interval_hours" => Ok(GeneratedField::IntervalHours),
                            "keepCount" | "keep_count" => Ok(GeneratedField::KeepCount),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DatabaseBackupPolicy;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.DatabaseBackupPolicy")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DatabaseBackupPolicy, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut interval_hours__ = None;
                let mut keep_count__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IntervalHours => {
                            if interval_hours__.is_some() {
                                return Err(serde::de::Error::duplicate_field("intervalHours"));
                            }
                            interval_hours__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::KeepCount => {
                            if keep_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keepCount"));
                            }
                            keep_count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DatabaseBackupPolicy {
                    interval_hours: interval_hours__.unwrap_or_default(),
                    keep_count: keep_count__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.DatabaseBackupPolicy", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DatabaseBackupState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "DATABASE_BACKUP_STATE_UNSPECIFIED",
            Self::Running => "DATABASE_BACKUP_STATE_RUNNING",
            Self::Completed => "DATABASE_BACKUP_STATE_COMPLETED",
            Self::Failed => "DATABASE_BACKUP_STATE_FAILED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for DatabaseBackupState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "DATABASE_BACKUP_STATE_UNSPECIFIED",
            "DATABASE_BACKUP_STATE_RUNNING",
            "DATABASE_BACKUP_STATE_COMPLETED",
            "DATABASE_BACKUP_STATE_FAILED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DatabaseBackupState;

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
                    "DATABASE_BACKUP_STATE_UNSPECIFIED" => Ok(DatabaseBackupState::Unspecified),
                    "DATABASE_BACKUP_STATE_RUNNING" => Ok(DatabaseBackupState::Running),
                    "DATABASE_BACKUP_STATE_COMPLETED" => Ok(DatabaseBackupState::Completed),
                    "DATABASE_BACKUP_STATE_FAILED" => Ok(DatabaseBackupState::Failed),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for DatabaseRetentionPolicy {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "DATABASE_RETENTION_POLICY_UNSPECIFIED",
            Self::Retain => "DATABASE_RETENTION_POLICY_RETAIN",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for DatabaseRetentionPolicy {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "DATABASE_RETENTION_POLICY_UNSPECIFIED",
            "DATABASE_RETENTION_POLICY_RETAIN",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DatabaseRetentionPolicy;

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
                    "DATABASE_RETENTION_POLICY_UNSPECIFIED" => Ok(DatabaseRetentionPolicy::Unspecified),
                    "DATABASE_RETENTION_POLICY_RETAIN" => Ok(DatabaseRetentionPolicy::Retain),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for DatabaseRevisionSpec {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.engine_version.is_empty() {
            len += 1;
        }
        if self.image.is_some() {
            len += 1;
        }
        if self.storage_gib != 0 {
            len += 1;
        }
        if self.resources.is_some() {
            len += 1;
        }
        if self.private_port != 0 {
            len += 1;
        }
        if !self.role_name.is_empty() {
            len += 1;
        }
        if !self.credential_ref_id.is_empty() {
            len += 1;
        }
        if !self.credential_version.is_empty() {
            len += 1;
        }
        if self.backup_policy.is_some() {
            len += 1;
        }
        if self.retention_policy != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.DatabaseRevisionSpec", len)?;
        if !self.engine_version.is_empty() {
            struct_ser.serialize_field("engine_version", &self.engine_version)?;
        }
        if let Some(v) = self.image.as_ref() {
            struct_ser.serialize_field("image", v)?;
        }
        if self.storage_gib != 0 {
            struct_ser.serialize_field("storage_gib", &self.storage_gib)?;
        }
        if let Some(v) = self.resources.as_ref() {
            struct_ser.serialize_field("resources", v)?;
        }
        if self.private_port != 0 {
            struct_ser.serialize_field("private_port", &self.private_port)?;
        }
        if !self.role_name.is_empty() {
            struct_ser.serialize_field("role_name", &self.role_name)?;
        }
        if !self.credential_ref_id.is_empty() {
            struct_ser.serialize_field("credential_ref_id", &self.credential_ref_id)?;
        }
        if !self.credential_version.is_empty() {
            struct_ser.serialize_field("credential_version", &self.credential_version)?;
        }
        if let Some(v) = self.backup_policy.as_ref() {
            struct_ser.serialize_field("backup_policy", v)?;
        }
        if self.retention_policy != 0 {
            let v = DatabaseRetentionPolicy::try_from(self.retention_policy)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.retention_policy)))?;
            struct_ser.serialize_field("retention_policy", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DatabaseRevisionSpec {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "engine_version",
            "engineVersion",
            "image",
            "storage_gib",
            "storageGib",
            "resources",
            "private_port",
            "privatePort",
            "role_name",
            "roleName",
            "credential_ref_id",
            "credentialRefId",
            "credential_version",
            "credentialVersion",
            "backup_policy",
            "backupPolicy",
            "retention_policy",
            "retentionPolicy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EngineVersion,
            Image,
            StorageGib,
            Resources,
            PrivatePort,
            RoleName,
            CredentialRefId,
            CredentialVersion,
            BackupPolicy,
            RetentionPolicy,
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
                            "engineVersion" | "engine_version" => Ok(GeneratedField::EngineVersion),
                            "image" => Ok(GeneratedField::Image),
                            "storageGib" | "storage_gib" => Ok(GeneratedField::StorageGib),
                            "resources" => Ok(GeneratedField::Resources),
                            "privatePort" | "private_port" => Ok(GeneratedField::PrivatePort),
                            "roleName" | "role_name" => Ok(GeneratedField::RoleName),
                            "credentialRefId" | "credential_ref_id" => Ok(GeneratedField::CredentialRefId),
                            "credentialVersion" | "credential_version" => Ok(GeneratedField::CredentialVersion),
                            "backupPolicy" | "backup_policy" => Ok(GeneratedField::BackupPolicy),
                            "retentionPolicy" | "retention_policy" => Ok(GeneratedField::RetentionPolicy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DatabaseRevisionSpec;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.DatabaseRevisionSpec")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DatabaseRevisionSpec, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut engine_version__ = None;
                let mut image__ = None;
                let mut storage_gib__ = None;
                let mut resources__ = None;
                let mut private_port__ = None;
                let mut role_name__ = None;
                let mut credential_ref_id__ = None;
                let mut credential_version__ = None;
                let mut backup_policy__ = None;
                let mut retention_policy__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EngineVersion => {
                            if engine_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("engineVersion"));
                            }
                            engine_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = map_.next_value()?;
                        }
                        GeneratedField::StorageGib => {
                            if storage_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("storageGib"));
                            }
                            storage_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Resources => {
                            if resources__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resources"));
                            }
                            resources__ = map_.next_value()?;
                        }
                        GeneratedField::PrivatePort => {
                            if private_port__.is_some() {
                                return Err(serde::de::Error::duplicate_field("privatePort"));
                            }
                            private_port__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RoleName => {
                            if role_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("roleName"));
                            }
                            role_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CredentialRefId => {
                            if credential_ref_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialRefId"));
                            }
                            credential_ref_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CredentialVersion => {
                            if credential_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialVersion"));
                            }
                            credential_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BackupPolicy => {
                            if backup_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backupPolicy"));
                            }
                            backup_policy__ = map_.next_value()?;
                        }
                        GeneratedField::RetentionPolicy => {
                            if retention_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("retentionPolicy"));
                            }
                            retention_policy__ = Some(map_.next_value::<DatabaseRetentionPolicy>()? as i32);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DatabaseRevisionSpec {
                    engine_version: engine_version__.unwrap_or_default(),
                    image: image__,
                    storage_gib: storage_gib__.unwrap_or_default(),
                    resources: resources__,
                    private_port: private_port__.unwrap_or_default(),
                    role_name: role_name__.unwrap_or_default(),
                    credential_ref_id: credential_ref_id__.unwrap_or_default(),
                    credential_version: credential_version__.unwrap_or_default(),
                    backup_policy: backup_policy__,
                    retention_policy: retention_policy__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.DatabaseRevisionSpec", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DatabaseState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "DATABASE_STATE_UNSPECIFIED",
            Self::Provisioning => "DATABASE_STATE_PROVISIONING",
            Self::Running => "DATABASE_STATE_RUNNING",
            Self::Stopped => "DATABASE_STATE_STOPPED",
            Self::Restoring => "DATABASE_STATE_RESTORING",
            Self::Failed => "DATABASE_STATE_FAILED",
            Self::Retained => "DATABASE_STATE_RETAINED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for DatabaseState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "DATABASE_STATE_UNSPECIFIED",
            "DATABASE_STATE_PROVISIONING",
            "DATABASE_STATE_RUNNING",
            "DATABASE_STATE_STOPPED",
            "DATABASE_STATE_RESTORING",
            "DATABASE_STATE_FAILED",
            "DATABASE_STATE_RETAINED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DatabaseState;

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
                    "DATABASE_STATE_UNSPECIFIED" => Ok(DatabaseState::Unspecified),
                    "DATABASE_STATE_PROVISIONING" => Ok(DatabaseState::Provisioning),
                    "DATABASE_STATE_RUNNING" => Ok(DatabaseState::Running),
                    "DATABASE_STATE_STOPPED" => Ok(DatabaseState::Stopped),
                    "DATABASE_STATE_RESTORING" => Ok(DatabaseState::Restoring),
                    "DATABASE_STATE_FAILED" => Ok(DatabaseState::Failed),
                    "DATABASE_STATE_RETAINED" => Ok(DatabaseState::Retained),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ExposureVisibility {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "EXPOSURE_VISIBILITY_UNSPECIFIED",
            Self::InternalPrivate => "EXPOSURE_VISIBILITY_INTERNAL_PRIVATE",
            Self::ExternalPublic => "EXPOSURE_VISIBILITY_EXTERNAL_PUBLIC",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ExposureVisibility {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "EXPOSURE_VISIBILITY_UNSPECIFIED",
            "EXPOSURE_VISIBILITY_INTERNAL_PRIVATE",
            "EXPOSURE_VISIBILITY_EXTERNAL_PUBLIC",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ExposureVisibility;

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
                    "EXPOSURE_VISIBILITY_UNSPECIFIED" => Ok(ExposureVisibility::Unspecified),
                    "EXPOSURE_VISIBILITY_INTERNAL_PRIVATE" => Ok(ExposureVisibility::InternalPrivate),
                    "EXPOSURE_VISIBILITY_EXTERNAL_PUBLIC" => Ok(ExposureVisibility::ExternalPublic),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ImagePinPurpose {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "IMAGE_PIN_PURPOSE_UNSPECIFIED",
            Self::Deployed => "IMAGE_PIN_PURPOSE_DEPLOYED",
            Self::Rollback => "IMAGE_PIN_PURPOSE_ROLLBACK",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ImagePinPurpose {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "IMAGE_PIN_PURPOSE_UNSPECIFIED",
            "IMAGE_PIN_PURPOSE_DEPLOYED",
            "IMAGE_PIN_PURPOSE_ROLLBACK",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImagePinPurpose;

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
                    "IMAGE_PIN_PURPOSE_UNSPECIFIED" => Ok(ImagePinPurpose::Unspecified),
                    "IMAGE_PIN_PURPOSE_DEPLOYED" => Ok(ImagePinPurpose::Deployed),
                    "IMAGE_PIN_PURPOSE_ROLLBACK" => Ok(ImagePinPurpose::Rollback),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ImagePinState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "IMAGE_PIN_STATE_UNSPECIFIED",
            Self::Pending => "IMAGE_PIN_STATE_PENDING",
            Self::Pinned => "IMAGE_PIN_STATE_PINNED",
            Self::Drifted => "IMAGE_PIN_STATE_DRIFTED",
            Self::Unknown => "IMAGE_PIN_STATE_UNKNOWN",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ImagePinState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "IMAGE_PIN_STATE_UNSPECIFIED",
            "IMAGE_PIN_STATE_PENDING",
            "IMAGE_PIN_STATE_PINNED",
            "IMAGE_PIN_STATE_DRIFTED",
            "IMAGE_PIN_STATE_UNKNOWN",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImagePinState;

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
                    "IMAGE_PIN_STATE_UNSPECIFIED" => Ok(ImagePinState::Unspecified),
                    "IMAGE_PIN_STATE_PENDING" => Ok(ImagePinState::Pending),
                    "IMAGE_PIN_STATE_PINNED" => Ok(ImagePinState::Pinned),
                    "IMAGE_PIN_STATE_DRIFTED" => Ok(ImagePinState::Drifted),
                    "IMAGE_PIN_STATE_UNKNOWN" => Ok(ImagePinState::Unknown),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ImagePinSubject {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "IMAGE_PIN_SUBJECT_UNSPECIFIED",
            Self::Component => "IMAGE_PIN_SUBJECT_COMPONENT",
            Self::Database => "IMAGE_PIN_SUBJECT_DATABASE",
            Self::Job => "IMAGE_PIN_SUBJECT_JOB",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ImagePinSubject {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "IMAGE_PIN_SUBJECT_UNSPECIFIED",
            "IMAGE_PIN_SUBJECT_COMPONENT",
            "IMAGE_PIN_SUBJECT_DATABASE",
            "IMAGE_PIN_SUBJECT_JOB",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImagePinSubject;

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
                    "IMAGE_PIN_SUBJECT_UNSPECIFIED" => Ok(ImagePinSubject::Unspecified),
                    "IMAGE_PIN_SUBJECT_COMPONENT" => Ok(ImagePinSubject::Component),
                    "IMAGE_PIN_SUBJECT_DATABASE" => Ok(ImagePinSubject::Database),
                    "IMAGE_PIN_SUBJECT_JOB" => Ok(ImagePinSubject::Job),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ImageRef {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.factory_repository_id.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ImageRef", len)?;
        if !self.factory_repository_id.is_empty() {
            struct_ser.serialize_field("factory_repository_id", &self.factory_repository_id)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ImageRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "factory_repository_id",
            "factoryRepositoryId",
            "digest",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            FactoryRepositoryId,
            Digest,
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
                            "factoryRepositoryId" | "factory_repository_id" => Ok(GeneratedField::FactoryRepositoryId),
                            "digest" => Ok(GeneratedField::Digest),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImageRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ImageRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ImageRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut factory_repository_id__ = None;
                let mut digest__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::FactoryRepositoryId => {
                            if factory_repository_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("factoryRepositoryId"));
                            }
                            factory_repository_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ImageRef {
                    factory_repository_id: factory_repository_id__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ImageRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IngressBinding {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.ingress_slot.is_empty() {
            len += 1;
        }
        if !self.front_component.is_empty() {
            len += 1;
        }
        if !self.front_port.is_empty() {
            len += 1;
        }
        if self.visibility != 0 {
            len += 1;
        }
        if self.state != 0 {
            len += 1;
        }
        if !self.pylon_route_id.is_empty() {
            len += 1;
        }
        if !self.pylon_endpoint_id.is_empty() {
            len += 1;
        }
        if !self.host.is_empty() {
            len += 1;
        }
        if self.pylon_route_revision != 0 {
            len += 1;
        }
        if self.forward_authorization_verified {
            len += 1;
        }
        if self.preserve_host_verified {
            len += 1;
        }
        if self.protected_hop_verified {
            len += 1;
        }
        if self.verified_at.is_some() {
            len += 1;
        }
        if !self.revision_id.is_empty() {
            len += 1;
        }
        if self.pylon_endpoint_revision != 0 {
            len += 1;
        }
        if self.private_listener_verified {
            len += 1;
        }
        if self.access_policy_verified {
            len += 1;
        }
        if !self.upstream_tls_server_name.is_empty() {
            len += 1;
        }
        if self.upstream_tls_internal_ca_configured {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.IngressBinding", len)?;
        if !self.ingress_slot.is_empty() {
            struct_ser.serialize_field("ingress_slot", &self.ingress_slot)?;
        }
        if !self.front_component.is_empty() {
            struct_ser.serialize_field("front_component", &self.front_component)?;
        }
        if !self.front_port.is_empty() {
            struct_ser.serialize_field("front_port", &self.front_port)?;
        }
        if self.visibility != 0 {
            let v = ExposureVisibility::try_from(self.visibility)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.visibility)))?;
            struct_ser.serialize_field("visibility", &v)?;
        }
        if self.state != 0 {
            let v = IngressBindingState::try_from(self.state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.state)))?;
            struct_ser.serialize_field("state", &v)?;
        }
        if !self.pylon_route_id.is_empty() {
            struct_ser.serialize_field("pylon_route_id", &self.pylon_route_id)?;
        }
        if !self.pylon_endpoint_id.is_empty() {
            struct_ser.serialize_field("pylon_endpoint_id", &self.pylon_endpoint_id)?;
        }
        if !self.host.is_empty() {
            struct_ser.serialize_field("host", &self.host)?;
        }
        if self.pylon_route_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("pylon_route_revision", ToString::to_string(&self.pylon_route_revision).as_str())?;
        }
        if self.forward_authorization_verified {
            struct_ser.serialize_field("forward_authorization_verified", &self.forward_authorization_verified)?;
        }
        if self.preserve_host_verified {
            struct_ser.serialize_field("preserve_host_verified", &self.preserve_host_verified)?;
        }
        if self.protected_hop_verified {
            struct_ser.serialize_field("protected_hop_verified", &self.protected_hop_verified)?;
        }
        if let Some(v) = self.verified_at.as_ref() {
            struct_ser.serialize_field("verified_at", v)?;
        }
        if !self.revision_id.is_empty() {
            struct_ser.serialize_field("revision_id", &self.revision_id)?;
        }
        if self.pylon_endpoint_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("pylon_endpoint_revision", ToString::to_string(&self.pylon_endpoint_revision).as_str())?;
        }
        if self.private_listener_verified {
            struct_ser.serialize_field("private_listener_verified", &self.private_listener_verified)?;
        }
        if self.access_policy_verified {
            struct_ser.serialize_field("access_policy_verified", &self.access_policy_verified)?;
        }
        if !self.upstream_tls_server_name.is_empty() {
            struct_ser.serialize_field("upstream_tls_server_name", &self.upstream_tls_server_name)?;
        }
        if self.upstream_tls_internal_ca_configured {
            struct_ser.serialize_field("upstream_tls_internal_ca_configured", &self.upstream_tls_internal_ca_configured)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IngressBinding {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ingress_slot",
            "ingressSlot",
            "front_component",
            "frontComponent",
            "front_port",
            "frontPort",
            "visibility",
            "state",
            "pylon_route_id",
            "pylonRouteId",
            "pylon_endpoint_id",
            "pylonEndpointId",
            "host",
            "pylon_route_revision",
            "pylonRouteRevision",
            "forward_authorization_verified",
            "forwardAuthorizationVerified",
            "preserve_host_verified",
            "preserveHostVerified",
            "protected_hop_verified",
            "protectedHopVerified",
            "verified_at",
            "verifiedAt",
            "revision_id",
            "revisionId",
            "pylon_endpoint_revision",
            "pylonEndpointRevision",
            "private_listener_verified",
            "privateListenerVerified",
            "access_policy_verified",
            "accessPolicyVerified",
            "upstream_tls_server_name",
            "upstreamTlsServerName",
            "upstream_tls_internal_ca_configured",
            "upstreamTlsInternalCaConfigured",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IngressSlot,
            FrontComponent,
            FrontPort,
            Visibility,
            State,
            PylonRouteId,
            PylonEndpointId,
            Host,
            PylonRouteRevision,
            ForwardAuthorizationVerified,
            PreserveHostVerified,
            ProtectedHopVerified,
            VerifiedAt,
            RevisionId,
            PylonEndpointRevision,
            PrivateListenerVerified,
            AccessPolicyVerified,
            UpstreamTlsServerName,
            UpstreamTlsInternalCaConfigured,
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
                            "ingressSlot" | "ingress_slot" => Ok(GeneratedField::IngressSlot),
                            "frontComponent" | "front_component" => Ok(GeneratedField::FrontComponent),
                            "frontPort" | "front_port" => Ok(GeneratedField::FrontPort),
                            "visibility" => Ok(GeneratedField::Visibility),
                            "state" => Ok(GeneratedField::State),
                            "pylonRouteId" | "pylon_route_id" => Ok(GeneratedField::PylonRouteId),
                            "pylonEndpointId" | "pylon_endpoint_id" => Ok(GeneratedField::PylonEndpointId),
                            "host" => Ok(GeneratedField::Host),
                            "pylonRouteRevision" | "pylon_route_revision" => Ok(GeneratedField::PylonRouteRevision),
                            "forwardAuthorizationVerified" | "forward_authorization_verified" => Ok(GeneratedField::ForwardAuthorizationVerified),
                            "preserveHostVerified" | "preserve_host_verified" => Ok(GeneratedField::PreserveHostVerified),
                            "protectedHopVerified" | "protected_hop_verified" => Ok(GeneratedField::ProtectedHopVerified),
                            "verifiedAt" | "verified_at" => Ok(GeneratedField::VerifiedAt),
                            "revisionId" | "revision_id" => Ok(GeneratedField::RevisionId),
                            "pylonEndpointRevision" | "pylon_endpoint_revision" => Ok(GeneratedField::PylonEndpointRevision),
                            "privateListenerVerified" | "private_listener_verified" => Ok(GeneratedField::PrivateListenerVerified),
                            "accessPolicyVerified" | "access_policy_verified" => Ok(GeneratedField::AccessPolicyVerified),
                            "upstreamTlsServerName" | "upstream_tls_server_name" => Ok(GeneratedField::UpstreamTlsServerName),
                            "upstreamTlsInternalCaConfigured" | "upstream_tls_internal_ca_configured" => Ok(GeneratedField::UpstreamTlsInternalCaConfigured),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IngressBinding;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.IngressBinding")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IngressBinding, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut ingress_slot__ = None;
                let mut front_component__ = None;
                let mut front_port__ = None;
                let mut visibility__ = None;
                let mut state__ = None;
                let mut pylon_route_id__ = None;
                let mut pylon_endpoint_id__ = None;
                let mut host__ = None;
                let mut pylon_route_revision__ = None;
                let mut forward_authorization_verified__ = None;
                let mut preserve_host_verified__ = None;
                let mut protected_hop_verified__ = None;
                let mut verified_at__ = None;
                let mut revision_id__ = None;
                let mut pylon_endpoint_revision__ = None;
                let mut private_listener_verified__ = None;
                let mut access_policy_verified__ = None;
                let mut upstream_tls_server_name__ = None;
                let mut upstream_tls_internal_ca_configured__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IngressSlot => {
                            if ingress_slot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ingressSlot"));
                            }
                            ingress_slot__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FrontComponent => {
                            if front_component__.is_some() {
                                return Err(serde::de::Error::duplicate_field("frontComponent"));
                            }
                            front_component__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FrontPort => {
                            if front_port__.is_some() {
                                return Err(serde::de::Error::duplicate_field("frontPort"));
                            }
                            front_port__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Visibility => {
                            if visibility__.is_some() {
                                return Err(serde::de::Error::duplicate_field("visibility"));
                            }
                            visibility__ = Some(map_.next_value::<ExposureVisibility>()? as i32);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value::<IngressBindingState>()? as i32);
                        }
                        GeneratedField::PylonRouteId => {
                            if pylon_route_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pylonRouteId"));
                            }
                            pylon_route_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PylonEndpointId => {
                            if pylon_endpoint_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pylonEndpointId"));
                            }
                            pylon_endpoint_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Host => {
                            if host__.is_some() {
                                return Err(serde::de::Error::duplicate_field("host"));
                            }
                            host__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PylonRouteRevision => {
                            if pylon_route_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pylonRouteRevision"));
                            }
                            pylon_route_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ForwardAuthorizationVerified => {
                            if forward_authorization_verified__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forwardAuthorizationVerified"));
                            }
                            forward_authorization_verified__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PreserveHostVerified => {
                            if preserve_host_verified__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preserveHostVerified"));
                            }
                            preserve_host_verified__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProtectedHopVerified => {
                            if protected_hop_verified__.is_some() {
                                return Err(serde::de::Error::duplicate_field("protectedHopVerified"));
                            }
                            protected_hop_verified__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VerifiedAt => {
                            if verified_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedAt"));
                            }
                            verified_at__ = map_.next_value()?;
                        }
                        GeneratedField::RevisionId => {
                            if revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revisionId"));
                            }
                            revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PylonEndpointRevision => {
                            if pylon_endpoint_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pylonEndpointRevision"));
                            }
                            pylon_endpoint_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PrivateListenerVerified => {
                            if private_listener_verified__.is_some() {
                                return Err(serde::de::Error::duplicate_field("privateListenerVerified"));
                            }
                            private_listener_verified__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AccessPolicyVerified => {
                            if access_policy_verified__.is_some() {
                                return Err(serde::de::Error::duplicate_field("accessPolicyVerified"));
                            }
                            access_policy_verified__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpstreamTlsServerName => {
                            if upstream_tls_server_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstreamTlsServerName"));
                            }
                            upstream_tls_server_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpstreamTlsInternalCaConfigured => {
                            if upstream_tls_internal_ca_configured__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstreamTlsInternalCaConfigured"));
                            }
                            upstream_tls_internal_ca_configured__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IngressBinding {
                    ingress_slot: ingress_slot__.unwrap_or_default(),
                    front_component: front_component__.unwrap_or_default(),
                    front_port: front_port__.unwrap_or_default(),
                    visibility: visibility__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    pylon_route_id: pylon_route_id__.unwrap_or_default(),
                    pylon_endpoint_id: pylon_endpoint_id__.unwrap_or_default(),
                    host: host__.unwrap_or_default(),
                    pylon_route_revision: pylon_route_revision__.unwrap_or_default(),
                    forward_authorization_verified: forward_authorization_verified__.unwrap_or_default(),
                    preserve_host_verified: preserve_host_verified__.unwrap_or_default(),
                    protected_hop_verified: protected_hop_verified__.unwrap_or_default(),
                    verified_at: verified_at__,
                    revision_id: revision_id__.unwrap_or_default(),
                    pylon_endpoint_revision: pylon_endpoint_revision__.unwrap_or_default(),
                    private_listener_verified: private_listener_verified__.unwrap_or_default(),
                    access_policy_verified: access_policy_verified__.unwrap_or_default(),
                    upstream_tls_server_name: upstream_tls_server_name__.unwrap_or_default(),
                    upstream_tls_internal_ca_configured: upstream_tls_internal_ca_configured__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.IngressBinding", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IngressBindingState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "INGRESS_BINDING_STATE_UNSPECIFIED",
            Self::Pending => "INGRESS_BINDING_STATE_PENDING",
            Self::Bound => "INGRESS_BINDING_STATE_BOUND",
            Self::Mismatch => "INGRESS_BINDING_STATE_MISMATCH",
            Self::Unavailable => "INGRESS_BINDING_STATE_UNAVAILABLE",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for IngressBindingState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "INGRESS_BINDING_STATE_UNSPECIFIED",
            "INGRESS_BINDING_STATE_PENDING",
            "INGRESS_BINDING_STATE_BOUND",
            "INGRESS_BINDING_STATE_MISMATCH",
            "INGRESS_BINDING_STATE_UNAVAILABLE",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IngressBindingState;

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
                    "INGRESS_BINDING_STATE_UNSPECIFIED" => Ok(IngressBindingState::Unspecified),
                    "INGRESS_BINDING_STATE_PENDING" => Ok(IngressBindingState::Pending),
                    "INGRESS_BINDING_STATE_BOUND" => Ok(IngressBindingState::Bound),
                    "INGRESS_BINDING_STATE_MISMATCH" => Ok(IngressBindingState::Mismatch),
                    "INGRESS_BINDING_STATE_UNAVAILABLE" => Ok(IngressBindingState::Unavailable),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for IngressIntent {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.ingress_slot.is_empty() {
            len += 1;
        }
        if !self.front_component.is_empty() {
            len += 1;
        }
        if !self.front_port.is_empty() {
            len += 1;
        }
        if self.visibility != 0 {
            len += 1;
        }
        if self.app_native_auth {
            len += 1;
        }
        if self.forward_authorization {
            len += 1;
        }
        if self.preserve_host {
            len += 1;
        }
        if self.require_protected_upstream_hop {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.IngressIntent", len)?;
        if !self.ingress_slot.is_empty() {
            struct_ser.serialize_field("ingress_slot", &self.ingress_slot)?;
        }
        if !self.front_component.is_empty() {
            struct_ser.serialize_field("front_component", &self.front_component)?;
        }
        if !self.front_port.is_empty() {
            struct_ser.serialize_field("front_port", &self.front_port)?;
        }
        if self.visibility != 0 {
            let v = ExposureVisibility::try_from(self.visibility)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.visibility)))?;
            struct_ser.serialize_field("visibility", &v)?;
        }
        if self.app_native_auth {
            struct_ser.serialize_field("app_native_auth", &self.app_native_auth)?;
        }
        if self.forward_authorization {
            struct_ser.serialize_field("forward_authorization", &self.forward_authorization)?;
        }
        if self.preserve_host {
            struct_ser.serialize_field("preserve_host", &self.preserve_host)?;
        }
        if self.require_protected_upstream_hop {
            struct_ser.serialize_field("require_protected_upstream_hop", &self.require_protected_upstream_hop)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IngressIntent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ingress_slot",
            "ingressSlot",
            "front_component",
            "frontComponent",
            "front_port",
            "frontPort",
            "visibility",
            "app_native_auth",
            "appNativeAuth",
            "forward_authorization",
            "forwardAuthorization",
            "preserve_host",
            "preserveHost",
            "require_protected_upstream_hop",
            "requireProtectedUpstreamHop",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IngressSlot,
            FrontComponent,
            FrontPort,
            Visibility,
            AppNativeAuth,
            ForwardAuthorization,
            PreserveHost,
            RequireProtectedUpstreamHop,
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
                            "ingressSlot" | "ingress_slot" => Ok(GeneratedField::IngressSlot),
                            "frontComponent" | "front_component" => Ok(GeneratedField::FrontComponent),
                            "frontPort" | "front_port" => Ok(GeneratedField::FrontPort),
                            "visibility" => Ok(GeneratedField::Visibility),
                            "appNativeAuth" | "app_native_auth" => Ok(GeneratedField::AppNativeAuth),
                            "forwardAuthorization" | "forward_authorization" => Ok(GeneratedField::ForwardAuthorization),
                            "preserveHost" | "preserve_host" => Ok(GeneratedField::PreserveHost),
                            "requireProtectedUpstreamHop" | "require_protected_upstream_hop" => Ok(GeneratedField::RequireProtectedUpstreamHop),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IngressIntent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.IngressIntent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IngressIntent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut ingress_slot__ = None;
                let mut front_component__ = None;
                let mut front_port__ = None;
                let mut visibility__ = None;
                let mut app_native_auth__ = None;
                let mut forward_authorization__ = None;
                let mut preserve_host__ = None;
                let mut require_protected_upstream_hop__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IngressSlot => {
                            if ingress_slot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ingressSlot"));
                            }
                            ingress_slot__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FrontComponent => {
                            if front_component__.is_some() {
                                return Err(serde::de::Error::duplicate_field("frontComponent"));
                            }
                            front_component__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FrontPort => {
                            if front_port__.is_some() {
                                return Err(serde::de::Error::duplicate_field("frontPort"));
                            }
                            front_port__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Visibility => {
                            if visibility__.is_some() {
                                return Err(serde::de::Error::duplicate_field("visibility"));
                            }
                            visibility__ = Some(map_.next_value::<ExposureVisibility>()? as i32);
                        }
                        GeneratedField::AppNativeAuth => {
                            if app_native_auth__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appNativeAuth"));
                            }
                            app_native_auth__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ForwardAuthorization => {
                            if forward_authorization__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forwardAuthorization"));
                            }
                            forward_authorization__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PreserveHost => {
                            if preserve_host__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preserveHost"));
                            }
                            preserve_host__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RequireProtectedUpstreamHop => {
                            if require_protected_upstream_hop__.is_some() {
                                return Err(serde::de::Error::duplicate_field("requireProtectedUpstreamHop"));
                            }
                            require_protected_upstream_hop__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IngressIntent {
                    ingress_slot: ingress_slot__.unwrap_or_default(),
                    front_component: front_component__.unwrap_or_default(),
                    front_port: front_port__.unwrap_or_default(),
                    visibility: visibility__.unwrap_or_default(),
                    app_native_auth: app_native_auth__.unwrap_or_default(),
                    forward_authorization: forward_authorization__.unwrap_or_default(),
                    preserve_host: preserve_host__.unwrap_or_default(),
                    require_protected_upstream_hop: require_protected_upstream_hop__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.IngressIntent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Installation {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.installation_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.slug.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        if self.lifecycle_state != 0 {
            len += 1;
        }
        if self.desired_state != 0 {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        if !self.active_revision_id.is_empty() {
            len += 1;
        }
        if !self.last_healthy_revision_id.is_empty() {
            len += 1;
        }
        if !self.pending_revision_id.is_empty() {
            len += 1;
        }
        if !self.network_ref.is_empty() {
            len += 1;
        }
        if self.managed_database.is_some() {
            len += 1;
        }
        if !self.ingress.is_empty() {
            len += 1;
        }
        if self.uninstall_requested {
            len += 1;
        }
        if self.uninstalled_at.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.created_by.is_some() {
            len += 1;
        }
        if self.updated_by.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.Installation", len)?;
        if !self.installation_id.is_empty() {
            struct_ser.serialize_field("installation_id", &self.installation_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.slug.is_empty() {
            struct_ser.serialize_field("slug", &self.slug)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if self.lifecycle_state != 0 {
            let v = InstallationLifecycleState::try_from(self.lifecycle_state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.lifecycle_state)))?;
            struct_ser.serialize_field("lifecycle_state", &v)?;
        }
        if self.desired_state != 0 {
            let v = InstallationDesiredState::try_from(self.desired_state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.desired_state)))?;
            struct_ser.serialize_field("desired_state", &v)?;
        }
        if self.generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("generation", ToString::to_string(&self.generation).as_str())?;
        }
        if !self.active_revision_id.is_empty() {
            struct_ser.serialize_field("active_revision_id", &self.active_revision_id)?;
        }
        if !self.last_healthy_revision_id.is_empty() {
            struct_ser.serialize_field("last_healthy_revision_id", &self.last_healthy_revision_id)?;
        }
        if !self.pending_revision_id.is_empty() {
            struct_ser.serialize_field("pending_revision_id", &self.pending_revision_id)?;
        }
        if !self.network_ref.is_empty() {
            struct_ser.serialize_field("network_ref", &self.network_ref)?;
        }
        if let Some(v) = self.managed_database.as_ref() {
            struct_ser.serialize_field("managed_database", v)?;
        }
        if !self.ingress.is_empty() {
            struct_ser.serialize_field("ingress", &self.ingress)?;
        }
        if self.uninstall_requested {
            struct_ser.serialize_field("uninstall_requested", &self.uninstall_requested)?;
        }
        if let Some(v) = self.uninstalled_at.as_ref() {
            struct_ser.serialize_field("uninstalled_at", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.created_by.as_ref() {
            struct_ser.serialize_field("created_by", v)?;
        }
        if let Some(v) = self.updated_by.as_ref() {
            struct_ser.serialize_field("updated_by", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Installation {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "installation_id",
            "installationId",
            "project_id",
            "projectId",
            "slug",
            "display_name",
            "displayName",
            "lifecycle_state",
            "lifecycleState",
            "desired_state",
            "desiredState",
            "generation",
            "active_revision_id",
            "activeRevisionId",
            "last_healthy_revision_id",
            "lastHealthyRevisionId",
            "pending_revision_id",
            "pendingRevisionId",
            "network_ref",
            "networkRef",
            "managed_database",
            "managedDatabase",
            "ingress",
            "uninstall_requested",
            "uninstallRequested",
            "uninstalled_at",
            "uninstalledAt",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "created_by",
            "createdBy",
            "updated_by",
            "updatedBy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstallationId,
            ProjectId,
            Slug,
            DisplayName,
            LifecycleState,
            DesiredState,
            Generation,
            ActiveRevisionId,
            LastHealthyRevisionId,
            PendingRevisionId,
            NetworkRef,
            ManagedDatabase,
            Ingress,
            UninstallRequested,
            UninstalledAt,
            CreatedAt,
            UpdatedAt,
            CreatedBy,
            UpdatedBy,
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
                            "installationId" | "installation_id" => Ok(GeneratedField::InstallationId),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "slug" => Ok(GeneratedField::Slug),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "lifecycleState" | "lifecycle_state" => Ok(GeneratedField::LifecycleState),
                            "desiredState" | "desired_state" => Ok(GeneratedField::DesiredState),
                            "generation" => Ok(GeneratedField::Generation),
                            "activeRevisionId" | "active_revision_id" => Ok(GeneratedField::ActiveRevisionId),
                            "lastHealthyRevisionId" | "last_healthy_revision_id" => Ok(GeneratedField::LastHealthyRevisionId),
                            "pendingRevisionId" | "pending_revision_id" => Ok(GeneratedField::PendingRevisionId),
                            "networkRef" | "network_ref" => Ok(GeneratedField::NetworkRef),
                            "managedDatabase" | "managed_database" => Ok(GeneratedField::ManagedDatabase),
                            "ingress" => Ok(GeneratedField::Ingress),
                            "uninstallRequested" | "uninstall_requested" => Ok(GeneratedField::UninstallRequested),
                            "uninstalledAt" | "uninstalled_at" => Ok(GeneratedField::UninstalledAt),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "createdBy" | "created_by" => Ok(GeneratedField::CreatedBy),
                            "updatedBy" | "updated_by" => Ok(GeneratedField::UpdatedBy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Installation;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.Installation")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Installation, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut installation_id__ = None;
                let mut project_id__ = None;
                let mut slug__ = None;
                let mut display_name__ = None;
                let mut lifecycle_state__ = None;
                let mut desired_state__ = None;
                let mut generation__ = None;
                let mut active_revision_id__ = None;
                let mut last_healthy_revision_id__ = None;
                let mut pending_revision_id__ = None;
                let mut network_ref__ = None;
                let mut managed_database__ = None;
                let mut ingress__ = None;
                let mut uninstall_requested__ = None;
                let mut uninstalled_at__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut created_by__ = None;
                let mut updated_by__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstallationId => {
                            if installation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installationId"));
                            }
                            installation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Slug => {
                            if slug__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slug"));
                            }
                            slug__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LifecycleState => {
                            if lifecycle_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lifecycleState"));
                            }
                            lifecycle_state__ = Some(map_.next_value::<InstallationLifecycleState>()? as i32);
                        }
                        GeneratedField::DesiredState => {
                            if desired_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("desiredState"));
                            }
                            desired_state__ = Some(map_.next_value::<InstallationDesiredState>()? as i32);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ActiveRevisionId => {
                            if active_revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("activeRevisionId"));
                            }
                            active_revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastHealthyRevisionId => {
                            if last_healthy_revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastHealthyRevisionId"));
                            }
                            last_healthy_revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PendingRevisionId => {
                            if pending_revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pendingRevisionId"));
                            }
                            pending_revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NetworkRef => {
                            if network_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("networkRef"));
                            }
                            network_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ManagedDatabase => {
                            if managed_database__.is_some() {
                                return Err(serde::de::Error::duplicate_field("managedDatabase"));
                            }
                            managed_database__ = map_.next_value()?;
                        }
                        GeneratedField::Ingress => {
                            if ingress__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ingress"));
                            }
                            ingress__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UninstallRequested => {
                            if uninstall_requested__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uninstallRequested"));
                            }
                            uninstall_requested__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UninstalledAt => {
                            if uninstalled_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uninstalledAt"));
                            }
                            uninstalled_at__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedBy => {
                            if created_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdBy"));
                            }
                            created_by__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedBy => {
                            if updated_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedBy"));
                            }
                            updated_by__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Installation {
                    installation_id: installation_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    slug: slug__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    lifecycle_state: lifecycle_state__.unwrap_or_default(),
                    desired_state: desired_state__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    active_revision_id: active_revision_id__.unwrap_or_default(),
                    last_healthy_revision_id: last_healthy_revision_id__.unwrap_or_default(),
                    pending_revision_id: pending_revision_id__.unwrap_or_default(),
                    network_ref: network_ref__.unwrap_or_default(),
                    managed_database: managed_database__,
                    ingress: ingress__.unwrap_or_default(),
                    uninstall_requested: uninstall_requested__.unwrap_or_default(),
                    uninstalled_at: uninstalled_at__,
                    created_at: created_at__,
                    updated_at: updated_at__,
                    created_by: created_by__,
                    updated_by: updated_by__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.Installation", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for InstallationDesiredState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "INSTALLATION_DESIRED_STATE_UNSPECIFIED",
            Self::Running => "INSTALLATION_DESIRED_STATE_RUNNING",
            Self::Stopped => "INSTALLATION_DESIRED_STATE_STOPPED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for InstallationDesiredState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "INSTALLATION_DESIRED_STATE_UNSPECIFIED",
            "INSTALLATION_DESIRED_STATE_RUNNING",
            "INSTALLATION_DESIRED_STATE_STOPPED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = InstallationDesiredState;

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
                    "INSTALLATION_DESIRED_STATE_UNSPECIFIED" => Ok(InstallationDesiredState::Unspecified),
                    "INSTALLATION_DESIRED_STATE_RUNNING" => Ok(InstallationDesiredState::Running),
                    "INSTALLATION_DESIRED_STATE_STOPPED" => Ok(InstallationDesiredState::Stopped),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for InstallationLifecycleState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "INSTALLATION_LIFECYCLE_STATE_UNSPECIFIED",
            Self::Installing => "INSTALLATION_LIFECYCLE_STATE_INSTALLING",
            Self::Running => "INSTALLATION_LIFECYCLE_STATE_RUNNING",
            Self::Stopping => "INSTALLATION_LIFECYCLE_STATE_STOPPING",
            Self::Stopped => "INSTALLATION_LIFECYCLE_STATE_STOPPED",
            Self::Failed => "INSTALLATION_LIFECYCLE_STATE_FAILED",
            Self::Uninstalling => "INSTALLATION_LIFECYCLE_STATE_UNINSTALLING",
            Self::Uninstalled => "INSTALLATION_LIFECYCLE_STATE_UNINSTALLED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for InstallationLifecycleState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "INSTALLATION_LIFECYCLE_STATE_UNSPECIFIED",
            "INSTALLATION_LIFECYCLE_STATE_INSTALLING",
            "INSTALLATION_LIFECYCLE_STATE_RUNNING",
            "INSTALLATION_LIFECYCLE_STATE_STOPPING",
            "INSTALLATION_LIFECYCLE_STATE_STOPPED",
            "INSTALLATION_LIFECYCLE_STATE_FAILED",
            "INSTALLATION_LIFECYCLE_STATE_UNINSTALLING",
            "INSTALLATION_LIFECYCLE_STATE_UNINSTALLED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = InstallationLifecycleState;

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
                    "INSTALLATION_LIFECYCLE_STATE_UNSPECIFIED" => Ok(InstallationLifecycleState::Unspecified),
                    "INSTALLATION_LIFECYCLE_STATE_INSTALLING" => Ok(InstallationLifecycleState::Installing),
                    "INSTALLATION_LIFECYCLE_STATE_RUNNING" => Ok(InstallationLifecycleState::Running),
                    "INSTALLATION_LIFECYCLE_STATE_STOPPING" => Ok(InstallationLifecycleState::Stopping),
                    "INSTALLATION_LIFECYCLE_STATE_STOPPED" => Ok(InstallationLifecycleState::Stopped),
                    "INSTALLATION_LIFECYCLE_STATE_FAILED" => Ok(InstallationLifecycleState::Failed),
                    "INSTALLATION_LIFECYCLE_STATE_UNINSTALLING" => Ok(InstallationLifecycleState::Uninstalling),
                    "INSTALLATION_LIFECYCLE_STATE_UNINSTALLED" => Ok(InstallationLifecycleState::Uninstalled),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for InstallationStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.installation_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        if self.observed_generation != 0 {
            len += 1;
        }
        if self.lifecycle_state != 0 {
            len += 1;
        }
        if self.desired_state != 0 {
            len += 1;
        }
        if !self.components.is_empty() {
            len += 1;
        }
        if self.database.is_some() {
            len += 1;
        }
        if !self.ingress.is_empty() {
            len += 1;
        }
        if !self.pins.is_empty() {
            len += 1;
        }
        if !self.current_operation_id.is_empty() {
            len += 1;
        }
        if self.observed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.InstallationStatus", len)?;
        if !self.installation_id.is_empty() {
            struct_ser.serialize_field("installation_id", &self.installation_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if self.generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("generation", ToString::to_string(&self.generation).as_str())?;
        }
        if self.observed_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("observed_generation", ToString::to_string(&self.observed_generation).as_str())?;
        }
        if self.lifecycle_state != 0 {
            let v = InstallationLifecycleState::try_from(self.lifecycle_state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.lifecycle_state)))?;
            struct_ser.serialize_field("lifecycle_state", &v)?;
        }
        if self.desired_state != 0 {
            let v = InstallationDesiredState::try_from(self.desired_state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.desired_state)))?;
            struct_ser.serialize_field("desired_state", &v)?;
        }
        if !self.components.is_empty() {
            struct_ser.serialize_field("components", &self.components)?;
        }
        if let Some(v) = self.database.as_ref() {
            struct_ser.serialize_field("database", v)?;
        }
        if !self.ingress.is_empty() {
            struct_ser.serialize_field("ingress", &self.ingress)?;
        }
        if !self.pins.is_empty() {
            struct_ser.serialize_field("pins", &self.pins)?;
        }
        if !self.current_operation_id.is_empty() {
            struct_ser.serialize_field("current_operation_id", &self.current_operation_id)?;
        }
        if let Some(v) = self.observed_at.as_ref() {
            struct_ser.serialize_field("observed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for InstallationStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "installation_id",
            "installationId",
            "project_id",
            "projectId",
            "generation",
            "observed_generation",
            "observedGeneration",
            "lifecycle_state",
            "lifecycleState",
            "desired_state",
            "desiredState",
            "components",
            "database",
            "ingress",
            "pins",
            "current_operation_id",
            "currentOperationId",
            "observed_at",
            "observedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InstallationId,
            ProjectId,
            Generation,
            ObservedGeneration,
            LifecycleState,
            DesiredState,
            Components,
            Database,
            Ingress,
            Pins,
            CurrentOperationId,
            ObservedAt,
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
                            "installationId" | "installation_id" => Ok(GeneratedField::InstallationId),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "generation" => Ok(GeneratedField::Generation),
                            "observedGeneration" | "observed_generation" => Ok(GeneratedField::ObservedGeneration),
                            "lifecycleState" | "lifecycle_state" => Ok(GeneratedField::LifecycleState),
                            "desiredState" | "desired_state" => Ok(GeneratedField::DesiredState),
                            "components" => Ok(GeneratedField::Components),
                            "database" => Ok(GeneratedField::Database),
                            "ingress" => Ok(GeneratedField::Ingress),
                            "pins" => Ok(GeneratedField::Pins),
                            "currentOperationId" | "current_operation_id" => Ok(GeneratedField::CurrentOperationId),
                            "observedAt" | "observed_at" => Ok(GeneratedField::ObservedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = InstallationStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.InstallationStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<InstallationStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut installation_id__ = None;
                let mut project_id__ = None;
                let mut generation__ = None;
                let mut observed_generation__ = None;
                let mut lifecycle_state__ = None;
                let mut desired_state__ = None;
                let mut components__ = None;
                let mut database__ = None;
                let mut ingress__ = None;
                let mut pins__ = None;
                let mut current_operation_id__ = None;
                let mut observed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InstallationId => {
                            if installation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installationId"));
                            }
                            installation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ObservedGeneration => {
                            if observed_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("observedGeneration"));
                            }
                            observed_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::LifecycleState => {
                            if lifecycle_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lifecycleState"));
                            }
                            lifecycle_state__ = Some(map_.next_value::<InstallationLifecycleState>()? as i32);
                        }
                        GeneratedField::DesiredState => {
                            if desired_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("desiredState"));
                            }
                            desired_state__ = Some(map_.next_value::<InstallationDesiredState>()? as i32);
                        }
                        GeneratedField::Components => {
                            if components__.is_some() {
                                return Err(serde::de::Error::duplicate_field("components"));
                            }
                            components__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Database => {
                            if database__.is_some() {
                                return Err(serde::de::Error::duplicate_field("database"));
                            }
                            database__ = map_.next_value()?;
                        }
                        GeneratedField::Ingress => {
                            if ingress__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ingress"));
                            }
                            ingress__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Pins => {
                            if pins__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pins"));
                            }
                            pins__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentOperationId => {
                            if current_operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentOperationId"));
                            }
                            current_operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ObservedAt => {
                            if observed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("observedAt"));
                            }
                            observed_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(InstallationStatus {
                    installation_id: installation_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    observed_generation: observed_generation__.unwrap_or_default(),
                    lifecycle_state: lifecycle_state__.unwrap_or_default(),
                    desired_state: desired_state__.unwrap_or_default(),
                    components: components__.unwrap_or_default(),
                    database: database__,
                    ingress: ingress__.unwrap_or_default(),
                    pins: pins__.unwrap_or_default(),
                    current_operation_id: current_operation_id__.unwrap_or_default(),
                    observed_at: observed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.InstallationStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IssuedUpstreamCertificate {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.certificate_pem.is_empty() {
            len += 1;
        }
        if !self.ca_pem.is_empty() {
            len += 1;
        }
        if !self.cert_serial.is_empty() {
            len += 1;
        }
        if !self.cert_sha256.is_empty() {
            len += 1;
        }
        if self.not_before.is_some() {
            len += 1;
        }
        if self.not_after.is_some() {
            len += 1;
        }
        if !self.issuer_operation_id.is_empty() {
            len += 1;
        }
        if !self.dns_server_name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.IssuedUpstreamCertificate", len)?;
        if !self.certificate_pem.is_empty() {
            struct_ser.serialize_field("certificate_pem", &self.certificate_pem)?;
        }
        if !self.ca_pem.is_empty() {
            struct_ser.serialize_field("ca_pem", &self.ca_pem)?;
        }
        if !self.cert_serial.is_empty() {
            struct_ser.serialize_field("cert_serial", &self.cert_serial)?;
        }
        if !self.cert_sha256.is_empty() {
            struct_ser.serialize_field("cert_sha256", &self.cert_sha256)?;
        }
        if let Some(v) = self.not_before.as_ref() {
            struct_ser.serialize_field("not_before", v)?;
        }
        if let Some(v) = self.not_after.as_ref() {
            struct_ser.serialize_field("not_after", v)?;
        }
        if !self.issuer_operation_id.is_empty() {
            struct_ser.serialize_field("issuer_operation_id", &self.issuer_operation_id)?;
        }
        if !self.dns_server_name.is_empty() {
            struct_ser.serialize_field("dns_server_name", &self.dns_server_name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IssuedUpstreamCertificate {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "certificate_pem",
            "certificatePem",
            "ca_pem",
            "caPem",
            "cert_serial",
            "certSerial",
            "cert_sha256",
            "certSha256",
            "not_before",
            "notBefore",
            "not_after",
            "notAfter",
            "issuer_operation_id",
            "issuerOperationId",
            "dns_server_name",
            "dnsServerName",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CertificatePem,
            CaPem,
            CertSerial,
            CertSha256,
            NotBefore,
            NotAfter,
            IssuerOperationId,
            DnsServerName,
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
                            "certificatePem" | "certificate_pem" => Ok(GeneratedField::CertificatePem),
                            "caPem" | "ca_pem" => Ok(GeneratedField::CaPem),
                            "certSerial" | "cert_serial" => Ok(GeneratedField::CertSerial),
                            "certSha256" | "cert_sha256" => Ok(GeneratedField::CertSha256),
                            "notBefore" | "not_before" => Ok(GeneratedField::NotBefore),
                            "notAfter" | "not_after" => Ok(GeneratedField::NotAfter),
                            "issuerOperationId" | "issuer_operation_id" => Ok(GeneratedField::IssuerOperationId),
                            "dnsServerName" | "dns_server_name" => Ok(GeneratedField::DnsServerName),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IssuedUpstreamCertificate;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.IssuedUpstreamCertificate")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IssuedUpstreamCertificate, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut certificate_pem__ = None;
                let mut ca_pem__ = None;
                let mut cert_serial__ = None;
                let mut cert_sha256__ = None;
                let mut not_before__ = None;
                let mut not_after__ = None;
                let mut issuer_operation_id__ = None;
                let mut dns_server_name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CertificatePem => {
                            if certificate_pem__.is_some() {
                                return Err(serde::de::Error::duplicate_field("certificatePem"));
                            }
                            certificate_pem__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CaPem => {
                            if ca_pem__.is_some() {
                                return Err(serde::de::Error::duplicate_field("caPem"));
                            }
                            ca_pem__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CertSerial => {
                            if cert_serial__.is_some() {
                                return Err(serde::de::Error::duplicate_field("certSerial"));
                            }
                            cert_serial__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CertSha256 => {
                            if cert_sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("certSha256"));
                            }
                            cert_sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NotBefore => {
                            if not_before__.is_some() {
                                return Err(serde::de::Error::duplicate_field("notBefore"));
                            }
                            not_before__ = map_.next_value()?;
                        }
                        GeneratedField::NotAfter => {
                            if not_after__.is_some() {
                                return Err(serde::de::Error::duplicate_field("notAfter"));
                            }
                            not_after__ = map_.next_value()?;
                        }
                        GeneratedField::IssuerOperationId => {
                            if issuer_operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("issuerOperationId"));
                            }
                            issuer_operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DnsServerName => {
                            if dns_server_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dnsServerName"));
                            }
                            dns_server_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IssuedUpstreamCertificate {
                    certificate_pem: certificate_pem__.unwrap_or_default(),
                    ca_pem: ca_pem__.unwrap_or_default(),
                    cert_serial: cert_serial__.unwrap_or_default(),
                    cert_sha256: cert_sha256__.unwrap_or_default(),
                    not_before: not_before__,
                    not_after: not_after__,
                    issuer_operation_id: issuer_operation_id__.unwrap_or_default(),
                    dns_server_name: dns_server_name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.IssuedUpstreamCertificate", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListDatabaseBackupsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.backups.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ListDatabaseBackupsResponse", len)?;
        if !self.backups.is_empty() {
            struct_ser.serialize_field("backups", &self.backups)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListDatabaseBackupsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "backups",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Backups,
            NextPageToken,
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
                            "backups" => Ok(GeneratedField::Backups),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListDatabaseBackupsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ListDatabaseBackupsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListDatabaseBackupsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut backups__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Backups => {
                            if backups__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backups"));
                            }
                            backups__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListDatabaseBackupsResponse {
                    backups: backups__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ListDatabaseBackupsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListInstallationsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.installations.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ListInstallationsResponse", len)?;
        if !self.installations.is_empty() {
            struct_ser.serialize_field("installations", &self.installations)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListInstallationsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "installations",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Installations,
            NextPageToken,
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
                            "installations" => Ok(GeneratedField::Installations),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListInstallationsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ListInstallationsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListInstallationsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut installations__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Installations => {
                            if installations__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installations"));
                            }
                            installations__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListInstallationsResponse {
                    installations: installations__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ListInstallationsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListOneShotJobRunsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.job_runs.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ListOneShotJobRunsResponse", len)?;
        if !self.job_runs.is_empty() {
            struct_ser.serialize_field("job_runs", &self.job_runs)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListOneShotJobRunsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "job_runs",
            "jobRuns",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            JobRuns,
            NextPageToken,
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
                            "jobRuns" | "job_runs" => Ok(GeneratedField::JobRuns),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListOneShotJobRunsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ListOneShotJobRunsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListOneShotJobRunsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut job_runs__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::JobRuns => {
                            if job_runs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobRuns"));
                            }
                            job_runs__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListOneShotJobRunsResponse {
                    job_runs: job_runs__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ListOneShotJobRunsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListOperationsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.operations.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ListOperationsResponse", len)?;
        if !self.operations.is_empty() {
            struct_ser.serialize_field("operations", &self.operations)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListOperationsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "operations",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Operations,
            NextPageToken,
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
                            "operations" => Ok(GeneratedField::Operations),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListOperationsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ListOperationsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListOperationsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut operations__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Operations => {
                            if operations__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operations"));
                            }
                            operations__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListOperationsResponse {
                    operations: operations__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ListOperationsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListReleaseRevisionsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.revisions.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ListReleaseRevisionsResponse", len)?;
        if !self.revisions.is_empty() {
            struct_ser.serialize_field("revisions", &self.revisions)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListReleaseRevisionsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "revisions",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Revisions,
            NextPageToken,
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
                            "revisions" => Ok(GeneratedField::Revisions),
                            "nextPageToken" | "next_page_token" => Ok(GeneratedField::NextPageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListReleaseRevisionsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ListReleaseRevisionsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListReleaseRevisionsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut revisions__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Revisions => {
                            if revisions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revisions"));
                            }
                            revisions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextPageToken => {
                            if next_page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextPageToken"));
                            }
                            next_page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListReleaseRevisionsResponse {
                    revisions: revisions__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ListReleaseRevisionsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ManagedDatabase {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.database_id.is_empty() {
            len += 1;
        }
        if !self.installation_id.is_empty() {
            len += 1;
        }
        if self.state != 0 {
            len += 1;
        }
        if !self.engine_version.is_empty() {
            len += 1;
        }
        if self.image.is_some() {
            len += 1;
        }
        if !self.drive_ref.is_empty() {
            len += 1;
        }
        if self.storage_gib != 0 {
            len += 1;
        }
        if self.resources.is_some() {
            len += 1;
        }
        if self.private_port != 0 {
            len += 1;
        }
        if !self.role_name.is_empty() {
            len += 1;
        }
        if !self.credential_version.is_empty() {
            len += 1;
        }
        if self.backup_policy.is_some() {
            len += 1;
        }
        if self.retention_policy != 0 {
            len += 1;
        }
        if self.last_backup_at.is_some() {
            len += 1;
        }
        if !self.retained_drive_refs.is_empty() {
            len += 1;
        }
        if !self.credential_ref_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ManagedDatabase", len)?;
        if !self.database_id.is_empty() {
            struct_ser.serialize_field("database_id", &self.database_id)?;
        }
        if !self.installation_id.is_empty() {
            struct_ser.serialize_field("installation_id", &self.installation_id)?;
        }
        if self.state != 0 {
            let v = DatabaseState::try_from(self.state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.state)))?;
            struct_ser.serialize_field("state", &v)?;
        }
        if !self.engine_version.is_empty() {
            struct_ser.serialize_field("engine_version", &self.engine_version)?;
        }
        if let Some(v) = self.image.as_ref() {
            struct_ser.serialize_field("image", v)?;
        }
        if !self.drive_ref.is_empty() {
            struct_ser.serialize_field("drive_ref", &self.drive_ref)?;
        }
        if self.storage_gib != 0 {
            struct_ser.serialize_field("storage_gib", &self.storage_gib)?;
        }
        if let Some(v) = self.resources.as_ref() {
            struct_ser.serialize_field("resources", v)?;
        }
        if self.private_port != 0 {
            struct_ser.serialize_field("private_port", &self.private_port)?;
        }
        if !self.role_name.is_empty() {
            struct_ser.serialize_field("role_name", &self.role_name)?;
        }
        if !self.credential_version.is_empty() {
            struct_ser.serialize_field("credential_version", &self.credential_version)?;
        }
        if let Some(v) = self.backup_policy.as_ref() {
            struct_ser.serialize_field("backup_policy", v)?;
        }
        if self.retention_policy != 0 {
            let v = DatabaseRetentionPolicy::try_from(self.retention_policy)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.retention_policy)))?;
            struct_ser.serialize_field("retention_policy", &v)?;
        }
        if let Some(v) = self.last_backup_at.as_ref() {
            struct_ser.serialize_field("last_backup_at", v)?;
        }
        if !self.retained_drive_refs.is_empty() {
            struct_ser.serialize_field("retained_drive_refs", &self.retained_drive_refs)?;
        }
        if !self.credential_ref_id.is_empty() {
            struct_ser.serialize_field("credential_ref_id", &self.credential_ref_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ManagedDatabase {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "database_id",
            "databaseId",
            "installation_id",
            "installationId",
            "state",
            "engine_version",
            "engineVersion",
            "image",
            "drive_ref",
            "driveRef",
            "storage_gib",
            "storageGib",
            "resources",
            "private_port",
            "privatePort",
            "role_name",
            "roleName",
            "credential_version",
            "credentialVersion",
            "backup_policy",
            "backupPolicy",
            "retention_policy",
            "retentionPolicy",
            "last_backup_at",
            "lastBackupAt",
            "retained_drive_refs",
            "retainedDriveRefs",
            "credential_ref_id",
            "credentialRefId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            DatabaseId,
            InstallationId,
            State,
            EngineVersion,
            Image,
            DriveRef,
            StorageGib,
            Resources,
            PrivatePort,
            RoleName,
            CredentialVersion,
            BackupPolicy,
            RetentionPolicy,
            LastBackupAt,
            RetainedDriveRefs,
            CredentialRefId,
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
                            "databaseId" | "database_id" => Ok(GeneratedField::DatabaseId),
                            "installationId" | "installation_id" => Ok(GeneratedField::InstallationId),
                            "state" => Ok(GeneratedField::State),
                            "engineVersion" | "engine_version" => Ok(GeneratedField::EngineVersion),
                            "image" => Ok(GeneratedField::Image),
                            "driveRef" | "drive_ref" => Ok(GeneratedField::DriveRef),
                            "storageGib" | "storage_gib" => Ok(GeneratedField::StorageGib),
                            "resources" => Ok(GeneratedField::Resources),
                            "privatePort" | "private_port" => Ok(GeneratedField::PrivatePort),
                            "roleName" | "role_name" => Ok(GeneratedField::RoleName),
                            "credentialVersion" | "credential_version" => Ok(GeneratedField::CredentialVersion),
                            "backupPolicy" | "backup_policy" => Ok(GeneratedField::BackupPolicy),
                            "retentionPolicy" | "retention_policy" => Ok(GeneratedField::RetentionPolicy),
                            "lastBackupAt" | "last_backup_at" => Ok(GeneratedField::LastBackupAt),
                            "retainedDriveRefs" | "retained_drive_refs" => Ok(GeneratedField::RetainedDriveRefs),
                            "credentialRefId" | "credential_ref_id" => Ok(GeneratedField::CredentialRefId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ManagedDatabase;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ManagedDatabase")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ManagedDatabase, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut database_id__ = None;
                let mut installation_id__ = None;
                let mut state__ = None;
                let mut engine_version__ = None;
                let mut image__ = None;
                let mut drive_ref__ = None;
                let mut storage_gib__ = None;
                let mut resources__ = None;
                let mut private_port__ = None;
                let mut role_name__ = None;
                let mut credential_version__ = None;
                let mut backup_policy__ = None;
                let mut retention_policy__ = None;
                let mut last_backup_at__ = None;
                let mut retained_drive_refs__ = None;
                let mut credential_ref_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::DatabaseId => {
                            if database_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("databaseId"));
                            }
                            database_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstallationId => {
                            if installation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installationId"));
                            }
                            installation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value::<DatabaseState>()? as i32);
                        }
                        GeneratedField::EngineVersion => {
                            if engine_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("engineVersion"));
                            }
                            engine_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = map_.next_value()?;
                        }
                        GeneratedField::DriveRef => {
                            if drive_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("driveRef"));
                            }
                            drive_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StorageGib => {
                            if storage_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("storageGib"));
                            }
                            storage_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Resources => {
                            if resources__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resources"));
                            }
                            resources__ = map_.next_value()?;
                        }
                        GeneratedField::PrivatePort => {
                            if private_port__.is_some() {
                                return Err(serde::de::Error::duplicate_field("privatePort"));
                            }
                            private_port__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RoleName => {
                            if role_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("roleName"));
                            }
                            role_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CredentialVersion => {
                            if credential_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialVersion"));
                            }
                            credential_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BackupPolicy => {
                            if backup_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backupPolicy"));
                            }
                            backup_policy__ = map_.next_value()?;
                        }
                        GeneratedField::RetentionPolicy => {
                            if retention_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("retentionPolicy"));
                            }
                            retention_policy__ = Some(map_.next_value::<DatabaseRetentionPolicy>()? as i32);
                        }
                        GeneratedField::LastBackupAt => {
                            if last_backup_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastBackupAt"));
                            }
                            last_backup_at__ = map_.next_value()?;
                        }
                        GeneratedField::RetainedDriveRefs => {
                            if retained_drive_refs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("retainedDriveRefs"));
                            }
                            retained_drive_refs__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CredentialRefId => {
                            if credential_ref_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialRefId"));
                            }
                            credential_ref_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ManagedDatabase {
                    database_id: database_id__.unwrap_or_default(),
                    installation_id: installation_id__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    engine_version: engine_version__.unwrap_or_default(),
                    image: image__,
                    drive_ref: drive_ref__.unwrap_or_default(),
                    storage_gib: storage_gib__.unwrap_or_default(),
                    resources: resources__,
                    private_port: private_port__.unwrap_or_default(),
                    role_name: role_name__.unwrap_or_default(),
                    credential_version: credential_version__.unwrap_or_default(),
                    backup_policy: backup_policy__,
                    retention_policy: retention_policy__.unwrap_or_default(),
                    last_backup_at: last_backup_at__,
                    retained_drive_refs: retained_drive_refs__.unwrap_or_default(),
                    credential_ref_id: credential_ref_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ManagedDatabase", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MigrationBinding {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.rollout_operation_id.is_empty() {
            len += 1;
        }
        if !self.target_revision_id.is_empty() {
            len += 1;
        }
        if !self.database_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.MigrationBinding", len)?;
        if !self.rollout_operation_id.is_empty() {
            struct_ser.serialize_field("rollout_operation_id", &self.rollout_operation_id)?;
        }
        if !self.target_revision_id.is_empty() {
            struct_ser.serialize_field("target_revision_id", &self.target_revision_id)?;
        }
        if !self.database_id.is_empty() {
            struct_ser.serialize_field("database_id", &self.database_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MigrationBinding {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "rollout_operation_id",
            "rolloutOperationId",
            "target_revision_id",
            "targetRevisionId",
            "database_id",
            "databaseId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            RolloutOperationId,
            TargetRevisionId,
            DatabaseId,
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
                            "rolloutOperationId" | "rollout_operation_id" => Ok(GeneratedField::RolloutOperationId),
                            "targetRevisionId" | "target_revision_id" => Ok(GeneratedField::TargetRevisionId),
                            "databaseId" | "database_id" => Ok(GeneratedField::DatabaseId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MigrationBinding;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.MigrationBinding")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MigrationBinding, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut rollout_operation_id__ = None;
                let mut target_revision_id__ = None;
                let mut database_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::RolloutOperationId => {
                            if rollout_operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rolloutOperationId"));
                            }
                            rollout_operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetRevisionId => {
                            if target_revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetRevisionId"));
                            }
                            target_revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DatabaseId => {
                            if database_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("databaseId"));
                            }
                            database_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MigrationBinding {
                    rollout_operation_id: rollout_operation_id__.unwrap_or_default(),
                    target_revision_id: target_revision_id__.unwrap_or_default(),
                    database_id: database_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.MigrationBinding", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MigrationCompatibility {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "MIGRATION_COMPATIBILITY_UNSPECIFIED",
            Self::CompatibleBackward => "MIGRATION_COMPATIBILITY_COMPATIBLE_BACKWARD",
            Self::DestructiveNoRollback => "MIGRATION_COMPATIBILITY_DESTRUCTIVE_NO_ROLLBACK",
            Self::MajorDbUpgrade => "MIGRATION_COMPATIBILITY_MAJOR_DB_UPGRADE",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for MigrationCompatibility {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "MIGRATION_COMPATIBILITY_UNSPECIFIED",
            "MIGRATION_COMPATIBILITY_COMPATIBLE_BACKWARD",
            "MIGRATION_COMPATIBILITY_DESTRUCTIVE_NO_ROLLBACK",
            "MIGRATION_COMPATIBILITY_MAJOR_DB_UPGRADE",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MigrationCompatibility;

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
                    "MIGRATION_COMPATIBILITY_UNSPECIFIED" => Ok(MigrationCompatibility::Unspecified),
                    "MIGRATION_COMPATIBILITY_COMPATIBLE_BACKWARD" => Ok(MigrationCompatibility::CompatibleBackward),
                    "MIGRATION_COMPATIBILITY_DESTRUCTIVE_NO_ROLLBACK" => Ok(MigrationCompatibility::DestructiveNoRollback),
                    "MIGRATION_COMPATIBILITY_MAJOR_DB_UPGRADE" => Ok(MigrationCompatibility::MajorDbUpgrade),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for OneShotJobPurpose {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "ONE_SHOT_JOB_PURPOSE_UNSPECIFIED",
            Self::PreSwitchMigration => "ONE_SHOT_JOB_PURPOSE_PRE_SWITCH_MIGRATION",
            Self::AdHocBootstrap => "ONE_SHOT_JOB_PURPOSE_AD_HOC_BOOTSTRAP",
            Self::AdHocMaintenance => "ONE_SHOT_JOB_PURPOSE_AD_HOC_MAINTENANCE",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for OneShotJobPurpose {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ONE_SHOT_JOB_PURPOSE_UNSPECIFIED",
            "ONE_SHOT_JOB_PURPOSE_PRE_SWITCH_MIGRATION",
            "ONE_SHOT_JOB_PURPOSE_AD_HOC_BOOTSTRAP",
            "ONE_SHOT_JOB_PURPOSE_AD_HOC_MAINTENANCE",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = OneShotJobPurpose;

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
                    "ONE_SHOT_JOB_PURPOSE_UNSPECIFIED" => Ok(OneShotJobPurpose::Unspecified),
                    "ONE_SHOT_JOB_PURPOSE_PRE_SWITCH_MIGRATION" => Ok(OneShotJobPurpose::PreSwitchMigration),
                    "ONE_SHOT_JOB_PURPOSE_AD_HOC_BOOTSTRAP" => Ok(OneShotJobPurpose::AdHocBootstrap),
                    "ONE_SHOT_JOB_PURPOSE_AD_HOC_MAINTENANCE" => Ok(OneShotJobPurpose::AdHocMaintenance),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for OneShotJobRun {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.job_run_id.is_empty() {
            len += 1;
        }
        if !self.installation_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if self.purpose != 0 {
            len += 1;
        }
        if !self.operation_id.is_empty() {
            len += 1;
        }
        if self.migration.is_some() {
            len += 1;
        }
        if self.spec.is_some() {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        if self.state != 0 {
            len += 1;
        }
        if self.exit_code.is_some() {
            len += 1;
        }
        if self.error.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.started_at.is_some() {
            len += 1;
        }
        if self.finished_at.is_some() {
            len += 1;
        }
        if self.created_by.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.OneShotJobRun", len)?;
        if !self.job_run_id.is_empty() {
            struct_ser.serialize_field("job_run_id", &self.job_run_id)?;
        }
        if !self.installation_id.is_empty() {
            struct_ser.serialize_field("installation_id", &self.installation_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if self.purpose != 0 {
            let v = OneShotJobPurpose::try_from(self.purpose)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.purpose)))?;
            struct_ser.serialize_field("purpose", &v)?;
        }
        if !self.operation_id.is_empty() {
            struct_ser.serialize_field("operation_id", &self.operation_id)?;
        }
        if let Some(v) = self.migration.as_ref() {
            struct_ser.serialize_field("migration", v)?;
        }
        if let Some(v) = self.spec.as_ref() {
            struct_ser.serialize_field("spec", v)?;
        }
        if self.generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("generation", ToString::to_string(&self.generation).as_str())?;
        }
        if self.state != 0 {
            let v = OneShotJobState::try_from(self.state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.state)))?;
            struct_ser.serialize_field("state", &v)?;
        }
        if let Some(v) = self.exit_code.as_ref() {
            struct_ser.serialize_field("exit_code", v)?;
        }
        if let Some(v) = self.error.as_ref() {
            struct_ser.serialize_field("error", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.started_at.as_ref() {
            struct_ser.serialize_field("started_at", v)?;
        }
        if let Some(v) = self.finished_at.as_ref() {
            struct_ser.serialize_field("finished_at", v)?;
        }
        if let Some(v) = self.created_by.as_ref() {
            struct_ser.serialize_field("created_by", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for OneShotJobRun {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "job_run_id",
            "jobRunId",
            "installation_id",
            "installationId",
            "project_id",
            "projectId",
            "purpose",
            "operation_id",
            "operationId",
            "migration",
            "spec",
            "generation",
            "state",
            "exit_code",
            "exitCode",
            "error",
            "created_at",
            "createdAt",
            "started_at",
            "startedAt",
            "finished_at",
            "finishedAt",
            "created_by",
            "createdBy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            JobRunId,
            InstallationId,
            ProjectId,
            Purpose,
            OperationId,
            Migration,
            Spec,
            Generation,
            State,
            ExitCode,
            Error,
            CreatedAt,
            StartedAt,
            FinishedAt,
            CreatedBy,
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
                            "jobRunId" | "job_run_id" => Ok(GeneratedField::JobRunId),
                            "installationId" | "installation_id" => Ok(GeneratedField::InstallationId),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "purpose" => Ok(GeneratedField::Purpose),
                            "operationId" | "operation_id" => Ok(GeneratedField::OperationId),
                            "migration" => Ok(GeneratedField::Migration),
                            "spec" => Ok(GeneratedField::Spec),
                            "generation" => Ok(GeneratedField::Generation),
                            "state" => Ok(GeneratedField::State),
                            "exitCode" | "exit_code" => Ok(GeneratedField::ExitCode),
                            "error" => Ok(GeneratedField::Error),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
                            "finishedAt" | "finished_at" => Ok(GeneratedField::FinishedAt),
                            "createdBy" | "created_by" => Ok(GeneratedField::CreatedBy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = OneShotJobRun;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.OneShotJobRun")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<OneShotJobRun, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut job_run_id__ = None;
                let mut installation_id__ = None;
                let mut project_id__ = None;
                let mut purpose__ = None;
                let mut operation_id__ = None;
                let mut migration__ = None;
                let mut spec__ = None;
                let mut generation__ = None;
                let mut state__ = None;
                let mut exit_code__ = None;
                let mut error__ = None;
                let mut created_at__ = None;
                let mut started_at__ = None;
                let mut finished_at__ = None;
                let mut created_by__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::JobRunId => {
                            if job_run_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobRunId"));
                            }
                            job_run_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstallationId => {
                            if installation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installationId"));
                            }
                            installation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Purpose => {
                            if purpose__.is_some() {
                                return Err(serde::de::Error::duplicate_field("purpose"));
                            }
                            purpose__ = Some(map_.next_value::<OneShotJobPurpose>()? as i32);
                        }
                        GeneratedField::OperationId => {
                            if operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operationId"));
                            }
                            operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Migration => {
                            if migration__.is_some() {
                                return Err(serde::de::Error::duplicate_field("migration"));
                            }
                            migration__ = map_.next_value()?;
                        }
                        GeneratedField::Spec => {
                            if spec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("spec"));
                            }
                            spec__ = map_.next_value()?;
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value::<OneShotJobState>()? as i32);
                        }
                        GeneratedField::ExitCode => {
                            if exit_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exitCode"));
                            }
                            exit_code__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::StartedAt => {
                            if started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startedAt"));
                            }
                            started_at__ = map_.next_value()?;
                        }
                        GeneratedField::FinishedAt => {
                            if finished_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("finishedAt"));
                            }
                            finished_at__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedBy => {
                            if created_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdBy"));
                            }
                            created_by__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(OneShotJobRun {
                    job_run_id: job_run_id__.unwrap_or_default(),
                    installation_id: installation_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    purpose: purpose__.unwrap_or_default(),
                    operation_id: operation_id__.unwrap_or_default(),
                    migration: migration__,
                    spec: spec__,
                    generation: generation__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    exit_code: exit_code__,
                    error: error__,
                    created_at: created_at__,
                    started_at: started_at__,
                    finished_at: finished_at__,
                    created_by: created_by__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.OneShotJobRun", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for OneShotJobSpec {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if self.image.is_some() {
            len += 1;
        }
        if self.resources.is_some() {
            len += 1;
        }
        if !self.env.is_empty() {
            len += 1;
        }
        if !self.secret_files.is_empty() {
            len += 1;
        }
        if self.max_duration_sec != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.OneShotJobSpec", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.image.as_ref() {
            struct_ser.serialize_field("image", v)?;
        }
        if let Some(v) = self.resources.as_ref() {
            struct_ser.serialize_field("resources", v)?;
        }
        if !self.env.is_empty() {
            struct_ser.serialize_field("env", &self.env)?;
        }
        if !self.secret_files.is_empty() {
            struct_ser.serialize_field("secret_files", &self.secret_files)?;
        }
        if self.max_duration_sec != 0 {
            struct_ser.serialize_field("max_duration_sec", &self.max_duration_sec)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for OneShotJobSpec {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "image",
            "resources",
            "env",
            "secret_files",
            "secretFiles",
            "max_duration_sec",
            "maxDurationSec",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Image,
            Resources,
            Env,
            SecretFiles,
            MaxDurationSec,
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
                            "name" => Ok(GeneratedField::Name),
                            "image" => Ok(GeneratedField::Image),
                            "resources" => Ok(GeneratedField::Resources),
                            "env" => Ok(GeneratedField::Env),
                            "secretFiles" | "secret_files" => Ok(GeneratedField::SecretFiles),
                            "maxDurationSec" | "max_duration_sec" => Ok(GeneratedField::MaxDurationSec),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = OneShotJobSpec;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.OneShotJobSpec")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<OneShotJobSpec, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut image__ = None;
                let mut resources__ = None;
                let mut env__ = None;
                let mut secret_files__ = None;
                let mut max_duration_sec__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = map_.next_value()?;
                        }
                        GeneratedField::Resources => {
                            if resources__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resources"));
                            }
                            resources__ = map_.next_value()?;
                        }
                        GeneratedField::Env => {
                            if env__.is_some() {
                                return Err(serde::de::Error::duplicate_field("env"));
                            }
                            env__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::SecretFiles => {
                            if secret_files__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretFiles"));
                            }
                            secret_files__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MaxDurationSec => {
                            if max_duration_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxDurationSec"));
                            }
                            max_duration_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(OneShotJobSpec {
                    name: name__.unwrap_or_default(),
                    image: image__,
                    resources: resources__,
                    env: env__.unwrap_or_default(),
                    secret_files: secret_files__.unwrap_or_default(),
                    max_duration_sec: max_duration_sec__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.OneShotJobSpec", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for OneShotJobState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "ONE_SHOT_JOB_STATE_UNSPECIFIED",
            Self::Pending => "ONE_SHOT_JOB_STATE_PENDING",
            Self::Running => "ONE_SHOT_JOB_STATE_RUNNING",
            Self::Succeeded => "ONE_SHOT_JOB_STATE_SUCCEEDED",
            Self::Failed => "ONE_SHOT_JOB_STATE_FAILED",
            Self::OutcomeUnknown => "ONE_SHOT_JOB_STATE_OUTCOME_UNKNOWN",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for OneShotJobState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ONE_SHOT_JOB_STATE_UNSPECIFIED",
            "ONE_SHOT_JOB_STATE_PENDING",
            "ONE_SHOT_JOB_STATE_RUNNING",
            "ONE_SHOT_JOB_STATE_SUCCEEDED",
            "ONE_SHOT_JOB_STATE_FAILED",
            "ONE_SHOT_JOB_STATE_OUTCOME_UNKNOWN",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = OneShotJobState;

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
                    "ONE_SHOT_JOB_STATE_UNSPECIFIED" => Ok(OneShotJobState::Unspecified),
                    "ONE_SHOT_JOB_STATE_PENDING" => Ok(OneShotJobState::Pending),
                    "ONE_SHOT_JOB_STATE_RUNNING" => Ok(OneShotJobState::Running),
                    "ONE_SHOT_JOB_STATE_SUCCEEDED" => Ok(OneShotJobState::Succeeded),
                    "ONE_SHOT_JOB_STATE_FAILED" => Ok(OneShotJobState::Failed),
                    "ONE_SHOT_JOB_STATE_OUTCOME_UNKNOWN" => Ok(OneShotJobState::OutcomeUnknown),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for Operation {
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
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.installation_id.is_empty() {
            len += 1;
        }
        if self.kind != 0 {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        if !self.target_revision_id.is_empty() {
            len += 1;
        }
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.state != 0 {
            len += 1;
        }
        if self.error.is_some() {
            len += 1;
        }
        if !self.backup_id.is_empty() {
            len += 1;
        }
        if !self.job_run_id.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.finished_at.is_some() {
            len += 1;
        }
        if self.created_by.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.Operation", len)?;
        if !self.operation_id.is_empty() {
            struct_ser.serialize_field("operation_id", &self.operation_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.installation_id.is_empty() {
            struct_ser.serialize_field("installation_id", &self.installation_id)?;
        }
        if self.kind != 0 {
            let v = OperationKind::try_from(self.kind)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.kind)))?;
            struct_ser.serialize_field("kind", &v)?;
        }
        if self.generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("generation", ToString::to_string(&self.generation).as_str())?;
        }
        if !self.target_revision_id.is_empty() {
            struct_ser.serialize_field("target_revision_id", &self.target_revision_id)?;
        }
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.state != 0 {
            let v = OperationState::try_from(self.state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.state)))?;
            struct_ser.serialize_field("state", &v)?;
        }
        if let Some(v) = self.error.as_ref() {
            struct_ser.serialize_field("error", v)?;
        }
        if !self.backup_id.is_empty() {
            struct_ser.serialize_field("backup_id", &self.backup_id)?;
        }
        if !self.job_run_id.is_empty() {
            struct_ser.serialize_field("job_run_id", &self.job_run_id)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.finished_at.as_ref() {
            struct_ser.serialize_field("finished_at", v)?;
        }
        if let Some(v) = self.created_by.as_ref() {
            struct_ser.serialize_field("created_by", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Operation {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "operation_id",
            "operationId",
            "project_id",
            "projectId",
            "installation_id",
            "installationId",
            "kind",
            "generation",
            "target_revision_id",
            "targetRevisionId",
            "idempotency_key",
            "idempotencyKey",
            "state",
            "error",
            "backup_id",
            "backupId",
            "job_run_id",
            "jobRunId",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "finished_at",
            "finishedAt",
            "created_by",
            "createdBy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            OperationId,
            ProjectId,
            InstallationId,
            Kind,
            Generation,
            TargetRevisionId,
            IdempotencyKey,
            State,
            Error,
            BackupId,
            JobRunId,
            CreatedAt,
            UpdatedAt,
            FinishedAt,
            CreatedBy,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "installationId" | "installation_id" => Ok(GeneratedField::InstallationId),
                            "kind" => Ok(GeneratedField::Kind),
                            "generation" => Ok(GeneratedField::Generation),
                            "targetRevisionId" | "target_revision_id" => Ok(GeneratedField::TargetRevisionId),
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "state" => Ok(GeneratedField::State),
                            "error" => Ok(GeneratedField::Error),
                            "backupId" | "backup_id" => Ok(GeneratedField::BackupId),
                            "jobRunId" | "job_run_id" => Ok(GeneratedField::JobRunId),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "finishedAt" | "finished_at" => Ok(GeneratedField::FinishedAt),
                            "createdBy" | "created_by" => Ok(GeneratedField::CreatedBy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Operation;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.Operation")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Operation, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut operation_id__ = None;
                let mut project_id__ = None;
                let mut installation_id__ = None;
                let mut kind__ = None;
                let mut generation__ = None;
                let mut target_revision_id__ = None;
                let mut idempotency_key__ = None;
                let mut state__ = None;
                let mut error__ = None;
                let mut backup_id__ = None;
                let mut job_run_id__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut finished_at__ = None;
                let mut created_by__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::OperationId => {
                            if operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operationId"));
                            }
                            operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstallationId => {
                            if installation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installationId"));
                            }
                            installation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value::<OperationKind>()? as i32);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TargetRevisionId => {
                            if target_revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetRevisionId"));
                            }
                            target_revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value::<OperationState>()? as i32);
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = map_.next_value()?;
                        }
                        GeneratedField::BackupId => {
                            if backup_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backupId"));
                            }
                            backup_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::JobRunId => {
                            if job_run_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobRunId"));
                            }
                            job_run_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::FinishedAt => {
                            if finished_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("finishedAt"));
                            }
                            finished_at__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedBy => {
                            if created_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdBy"));
                            }
                            created_by__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Operation {
                    operation_id: operation_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    installation_id: installation_id__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    target_revision_id: target_revision_id__.unwrap_or_default(),
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    error: error__,
                    backup_id: backup_id__.unwrap_or_default(),
                    job_run_id: job_run_id__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    finished_at: finished_at__,
                    created_by: created_by__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.Operation", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for OperationKind {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "OPERATION_KIND_UNSPECIFIED",
            Self::Deploy => "OPERATION_KIND_DEPLOY",
            Self::Rollout => "OPERATION_KIND_ROLLOUT",
            Self::Rollback => "OPERATION_KIND_ROLLBACK",
            Self::Stop => "OPERATION_KIND_STOP",
            Self::Start => "OPERATION_KIND_START",
            Self::Uninstall => "OPERATION_KIND_UNINSTALL",
            Self::DbBackup => "OPERATION_KIND_DB_BACKUP",
            Self::DbRestore => "OPERATION_KIND_DB_RESTORE",
            Self::DbRotateCredentials => "OPERATION_KIND_DB_ROTATE_CREDENTIALS",
            Self::RunOneShotJob => "OPERATION_KIND_RUN_ONE_SHOT_JOB",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for OperationKind {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "OPERATION_KIND_UNSPECIFIED",
            "OPERATION_KIND_DEPLOY",
            "OPERATION_KIND_ROLLOUT",
            "OPERATION_KIND_ROLLBACK",
            "OPERATION_KIND_STOP",
            "OPERATION_KIND_START",
            "OPERATION_KIND_UNINSTALL",
            "OPERATION_KIND_DB_BACKUP",
            "OPERATION_KIND_DB_RESTORE",
            "OPERATION_KIND_DB_ROTATE_CREDENTIALS",
            "OPERATION_KIND_RUN_ONE_SHOT_JOB",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = OperationKind;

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
                    "OPERATION_KIND_UNSPECIFIED" => Ok(OperationKind::Unspecified),
                    "OPERATION_KIND_DEPLOY" => Ok(OperationKind::Deploy),
                    "OPERATION_KIND_ROLLOUT" => Ok(OperationKind::Rollout),
                    "OPERATION_KIND_ROLLBACK" => Ok(OperationKind::Rollback),
                    "OPERATION_KIND_STOP" => Ok(OperationKind::Stop),
                    "OPERATION_KIND_START" => Ok(OperationKind::Start),
                    "OPERATION_KIND_UNINSTALL" => Ok(OperationKind::Uninstall),
                    "OPERATION_KIND_DB_BACKUP" => Ok(OperationKind::DbBackup),
                    "OPERATION_KIND_DB_RESTORE" => Ok(OperationKind::DbRestore),
                    "OPERATION_KIND_DB_ROTATE_CREDENTIALS" => Ok(OperationKind::DbRotateCredentials),
                    "OPERATION_KIND_RUN_ONE_SHOT_JOB" => Ok(OperationKind::RunOneShotJob),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for OperationState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "OPERATION_STATE_UNSPECIFIED",
            Self::Pending => "OPERATION_STATE_PENDING",
            Self::Running => "OPERATION_STATE_RUNNING",
            Self::Blocked => "OPERATION_STATE_BLOCKED",
            Self::Succeeded => "OPERATION_STATE_SUCCEEDED",
            Self::Failed => "OPERATION_STATE_FAILED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for OperationState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "OPERATION_STATE_UNSPECIFIED",
            "OPERATION_STATE_PENDING",
            "OPERATION_STATE_RUNNING",
            "OPERATION_STATE_BLOCKED",
            "OPERATION_STATE_SUCCEEDED",
            "OPERATION_STATE_FAILED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = OperationState;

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
                    "OPERATION_STATE_UNSPECIFIED" => Ok(OperationState::Unspecified),
                    "OPERATION_STATE_PENDING" => Ok(OperationState::Pending),
                    "OPERATION_STATE_RUNNING" => Ok(OperationState::Running),
                    "OPERATION_STATE_BLOCKED" => Ok(OperationState::Blocked),
                    "OPERATION_STATE_SUCCEEDED" => Ok(OperationState::Succeeded),
                    "OPERATION_STATE_FAILED" => Ok(OperationState::Failed),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for PinStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.subject != 0 {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if self.purpose != 0 {
            len += 1;
        }
        if self.image.is_some() {
            len += 1;
        }
        if !self.pin_name.is_empty() {
            len += 1;
        }
        if self.pin_revision != 0 {
            len += 1;
        }
        if self.state != 0 {
            len += 1;
        }
        if self.keep_until.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.PinStatus", len)?;
        if self.subject != 0 {
            let v = ImagePinSubject::try_from(self.subject)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.subject)))?;
            struct_ser.serialize_field("subject", &v)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.purpose != 0 {
            let v = ImagePinPurpose::try_from(self.purpose)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.purpose)))?;
            struct_ser.serialize_field("purpose", &v)?;
        }
        if let Some(v) = self.image.as_ref() {
            struct_ser.serialize_field("image", v)?;
        }
        if !self.pin_name.is_empty() {
            struct_ser.serialize_field("pin_name", &self.pin_name)?;
        }
        if self.pin_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("pin_revision", ToString::to_string(&self.pin_revision).as_str())?;
        }
        if self.state != 0 {
            let v = ImagePinState::try_from(self.state)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.state)))?;
            struct_ser.serialize_field("state", &v)?;
        }
        if let Some(v) = self.keep_until.as_ref() {
            struct_ser.serialize_field("keep_until", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PinStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "subject",
            "name",
            "purpose",
            "image",
            "pin_name",
            "pinName",
            "pin_revision",
            "pinRevision",
            "state",
            "keep_until",
            "keepUntil",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Subject,
            Name,
            Purpose,
            Image,
            PinName,
            PinRevision,
            State,
            KeepUntil,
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
                            "subject" => Ok(GeneratedField::Subject),
                            "name" => Ok(GeneratedField::Name),
                            "purpose" => Ok(GeneratedField::Purpose),
                            "image" => Ok(GeneratedField::Image),
                            "pinName" | "pin_name" => Ok(GeneratedField::PinName),
                            "pinRevision" | "pin_revision" => Ok(GeneratedField::PinRevision),
                            "state" => Ok(GeneratedField::State),
                            "keepUntil" | "keep_until" => Ok(GeneratedField::KeepUntil),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PinStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.PinStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PinStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut subject__ = None;
                let mut name__ = None;
                let mut purpose__ = None;
                let mut image__ = None;
                let mut pin_name__ = None;
                let mut pin_revision__ = None;
                let mut state__ = None;
                let mut keep_until__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Subject => {
                            if subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subject"));
                            }
                            subject__ = Some(map_.next_value::<ImagePinSubject>()? as i32);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Purpose => {
                            if purpose__.is_some() {
                                return Err(serde::de::Error::duplicate_field("purpose"));
                            }
                            purpose__ = Some(map_.next_value::<ImagePinPurpose>()? as i32);
                        }
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = map_.next_value()?;
                        }
                        GeneratedField::PinName => {
                            if pin_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pinName"));
                            }
                            pin_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PinRevision => {
                            if pin_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pinRevision"));
                            }
                            pin_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value::<ImagePinState>()? as i32);
                        }
                        GeneratedField::KeepUntil => {
                            if keep_until__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keepUntil"));
                            }
                            keep_until__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PinStatus {
                    subject: subject__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    purpose: purpose__.unwrap_or_default(),
                    image: image__,
                    pin_name: pin_name__.unwrap_or_default(),
                    pin_revision: pin_revision__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    keep_until: keep_until__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.PinStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PortProtocol {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "PORT_PROTOCOL_UNSPECIFIED",
            Self::Http => "PORT_PROTOCOL_HTTP",
            Self::Https => "PORT_PROTOCOL_HTTPS",
            Self::Tcp => "PORT_PROTOCOL_TCP",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for PortProtocol {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "PORT_PROTOCOL_UNSPECIFIED",
            "PORT_PROTOCOL_HTTP",
            "PORT_PROTOCOL_HTTPS",
            "PORT_PROTOCOL_TCP",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PortProtocol;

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
                    "PORT_PROTOCOL_UNSPECIFIED" => Ok(PortProtocol::Unspecified),
                    "PORT_PROTOCOL_HTTP" => Ok(PortProtocol::Http),
                    "PORT_PROTOCOL_HTTPS" => Ok(PortProtocol::Https),
                    "PORT_PROTOCOL_TCP" => Ok(PortProtocol::Tcp),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ReadinessProbe {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.port_name.is_empty() {
            len += 1;
        }
        if !self.path.is_empty() {
            len += 1;
        }
        if self.interval_sec != 0 {
            len += 1;
        }
        if self.timeout_sec != 0 {
            len += 1;
        }
        if self.startup_timeout_sec != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ReadinessProbe", len)?;
        if !self.port_name.is_empty() {
            struct_ser.serialize_field("port_name", &self.port_name)?;
        }
        if !self.path.is_empty() {
            struct_ser.serialize_field("path", &self.path)?;
        }
        if self.interval_sec != 0 {
            struct_ser.serialize_field("interval_sec", &self.interval_sec)?;
        }
        if self.timeout_sec != 0 {
            struct_ser.serialize_field("timeout_sec", &self.timeout_sec)?;
        }
        if self.startup_timeout_sec != 0 {
            struct_ser.serialize_field("startup_timeout_sec", &self.startup_timeout_sec)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReadinessProbe {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "port_name",
            "portName",
            "path",
            "interval_sec",
            "intervalSec",
            "timeout_sec",
            "timeoutSec",
            "startup_timeout_sec",
            "startupTimeoutSec",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            PortName,
            Path,
            IntervalSec,
            TimeoutSec,
            StartupTimeoutSec,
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
                            "portName" | "port_name" => Ok(GeneratedField::PortName),
                            "path" => Ok(GeneratedField::Path),
                            "intervalSec" | "interval_sec" => Ok(GeneratedField::IntervalSec),
                            "timeoutSec" | "timeout_sec" => Ok(GeneratedField::TimeoutSec),
                            "startupTimeoutSec" | "startup_timeout_sec" => Ok(GeneratedField::StartupTimeoutSec),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReadinessProbe;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ReadinessProbe")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReadinessProbe, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut port_name__ = None;
                let mut path__ = None;
                let mut interval_sec__ = None;
                let mut timeout_sec__ = None;
                let mut startup_timeout_sec__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::PortName => {
                            if port_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("portName"));
                            }
                            port_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Path => {
                            if path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("path"));
                            }
                            path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::IntervalSec => {
                            if interval_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("intervalSec"));
                            }
                            interval_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TimeoutSec => {
                            if timeout_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timeoutSec"));
                            }
                            timeout_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::StartupTimeoutSec => {
                            if startup_timeout_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startupTimeoutSec"));
                            }
                            startup_timeout_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReadinessProbe {
                    port_name: port_name__.unwrap_or_default(),
                    path: path__.unwrap_or_default(),
                    interval_sec: interval_sec__.unwrap_or_default(),
                    timeout_sec: timeout_sec__.unwrap_or_default(),
                    startup_timeout_sec: startup_timeout_sec__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ReadinessProbe", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReleaseRevision {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.components.is_empty() {
            len += 1;
        }
        if self.database.is_some() {
            len += 1;
        }
        if !self.ingress.is_empty() {
            len += 1;
        }
        if self.pre_switch_job.is_some() {
            len += 1;
        }
        if self.migration_compatibility != 0 {
            len += 1;
        }
        if !self.schema_version.is_empty() {
            len += 1;
        }
        if self.catalog_source.is_some() {
            len += 1;
        }
        if !self.revision_id.is_empty() {
            len += 1;
        }
        if !self.installation_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if self.sequence != 0 {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.created_by.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ReleaseRevision", len)?;
        if !self.components.is_empty() {
            struct_ser.serialize_field("components", &self.components)?;
        }
        if let Some(v) = self.database.as_ref() {
            struct_ser.serialize_field("database", v)?;
        }
        if !self.ingress.is_empty() {
            struct_ser.serialize_field("ingress", &self.ingress)?;
        }
        if let Some(v) = self.pre_switch_job.as_ref() {
            struct_ser.serialize_field("pre_switch_job", v)?;
        }
        if self.migration_compatibility != 0 {
            let v = MigrationCompatibility::try_from(self.migration_compatibility)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.migration_compatibility)))?;
            struct_ser.serialize_field("migration_compatibility", &v)?;
        }
        if !self.schema_version.is_empty() {
            struct_ser.serialize_field("schema_version", &self.schema_version)?;
        }
        if let Some(v) = self.catalog_source.as_ref() {
            struct_ser.serialize_field("catalog_source", v)?;
        }
        if !self.revision_id.is_empty() {
            struct_ser.serialize_field("revision_id", &self.revision_id)?;
        }
        if !self.installation_id.is_empty() {
            struct_ser.serialize_field("installation_id", &self.installation_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if self.sequence != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("sequence", ToString::to_string(&self.sequence).as_str())?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.created_by.as_ref() {
            struct_ser.serialize_field("created_by", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReleaseRevision {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "components",
            "database",
            "ingress",
            "pre_switch_job",
            "preSwitchJob",
            "migration_compatibility",
            "migrationCompatibility",
            "schema_version",
            "schemaVersion",
            "catalog_source",
            "catalogSource",
            "revision_id",
            "revisionId",
            "installation_id",
            "installationId",
            "project_id",
            "projectId",
            "sequence",
            "created_at",
            "createdAt",
            "created_by",
            "createdBy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Components,
            Database,
            Ingress,
            PreSwitchJob,
            MigrationCompatibility,
            SchemaVersion,
            CatalogSource,
            RevisionId,
            InstallationId,
            ProjectId,
            Sequence,
            CreatedAt,
            CreatedBy,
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
                            "components" => Ok(GeneratedField::Components),
                            "database" => Ok(GeneratedField::Database),
                            "ingress" => Ok(GeneratedField::Ingress),
                            "preSwitchJob" | "pre_switch_job" => Ok(GeneratedField::PreSwitchJob),
                            "migrationCompatibility" | "migration_compatibility" => Ok(GeneratedField::MigrationCompatibility),
                            "schemaVersion" | "schema_version" => Ok(GeneratedField::SchemaVersion),
                            "catalogSource" | "catalog_source" => Ok(GeneratedField::CatalogSource),
                            "revisionId" | "revision_id" => Ok(GeneratedField::RevisionId),
                            "installationId" | "installation_id" => Ok(GeneratedField::InstallationId),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "sequence" => Ok(GeneratedField::Sequence),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "createdBy" | "created_by" => Ok(GeneratedField::CreatedBy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReleaseRevision;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ReleaseRevision")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReleaseRevision, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut components__ = None;
                let mut database__ = None;
                let mut ingress__ = None;
                let mut pre_switch_job__ = None;
                let mut migration_compatibility__ = None;
                let mut schema_version__ = None;
                let mut catalog_source__ = None;
                let mut revision_id__ = None;
                let mut installation_id__ = None;
                let mut project_id__ = None;
                let mut sequence__ = None;
                let mut created_at__ = None;
                let mut created_by__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Components => {
                            if components__.is_some() {
                                return Err(serde::de::Error::duplicate_field("components"));
                            }
                            components__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Database => {
                            if database__.is_some() {
                                return Err(serde::de::Error::duplicate_field("database"));
                            }
                            database__ = map_.next_value()?;
                        }
                        GeneratedField::Ingress => {
                            if ingress__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ingress"));
                            }
                            ingress__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PreSwitchJob => {
                            if pre_switch_job__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preSwitchJob"));
                            }
                            pre_switch_job__ = map_.next_value()?;
                        }
                        GeneratedField::MigrationCompatibility => {
                            if migration_compatibility__.is_some() {
                                return Err(serde::de::Error::duplicate_field("migrationCompatibility"));
                            }
                            migration_compatibility__ = Some(map_.next_value::<MigrationCompatibility>()? as i32);
                        }
                        GeneratedField::SchemaVersion => {
                            if schema_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("schemaVersion"));
                            }
                            schema_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CatalogSource => {
                            if catalog_source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("catalogSource"));
                            }
                            catalog_source__ = map_.next_value()?;
                        }
                        GeneratedField::RevisionId => {
                            if revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revisionId"));
                            }
                            revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstallationId => {
                            if installation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("installationId"));
                            }
                            installation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sequence => {
                            if sequence__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sequence"));
                            }
                            sequence__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedBy => {
                            if created_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdBy"));
                            }
                            created_by__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReleaseRevision {
                    components: components__.unwrap_or_default(),
                    database: database__,
                    ingress: ingress__.unwrap_or_default(),
                    pre_switch_job: pre_switch_job__,
                    migration_compatibility: migration_compatibility__.unwrap_or_default(),
                    schema_version: schema_version__.unwrap_or_default(),
                    catalog_source: catalog_source__,
                    revision_id: revision_id__.unwrap_or_default(),
                    installation_id: installation_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    sequence: sequence__.unwrap_or_default(),
                    created_at: created_at__,
                    created_by: created_by__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ReleaseRevision", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReleaseSpec {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.components.is_empty() {
            len += 1;
        }
        if self.database.is_some() {
            len += 1;
        }
        if !self.ingress.is_empty() {
            len += 1;
        }
        if self.pre_switch_job.is_some() {
            len += 1;
        }
        if self.migration_compatibility != 0 {
            len += 1;
        }
        if !self.schema_version.is_empty() {
            len += 1;
        }
        if self.catalog_source.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ReleaseSpec", len)?;
        if !self.components.is_empty() {
            struct_ser.serialize_field("components", &self.components)?;
        }
        if let Some(v) = self.database.as_ref() {
            struct_ser.serialize_field("database", v)?;
        }
        if !self.ingress.is_empty() {
            struct_ser.serialize_field("ingress", &self.ingress)?;
        }
        if let Some(v) = self.pre_switch_job.as_ref() {
            struct_ser.serialize_field("pre_switch_job", v)?;
        }
        if self.migration_compatibility != 0 {
            let v = MigrationCompatibility::try_from(self.migration_compatibility)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.migration_compatibility)))?;
            struct_ser.serialize_field("migration_compatibility", &v)?;
        }
        if !self.schema_version.is_empty() {
            struct_ser.serialize_field("schema_version", &self.schema_version)?;
        }
        if let Some(v) = self.catalog_source.as_ref() {
            struct_ser.serialize_field("catalog_source", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReleaseSpec {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "components",
            "database",
            "ingress",
            "pre_switch_job",
            "preSwitchJob",
            "migration_compatibility",
            "migrationCompatibility",
            "schema_version",
            "schemaVersion",
            "catalog_source",
            "catalogSource",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Components,
            Database,
            Ingress,
            PreSwitchJob,
            MigrationCompatibility,
            SchemaVersion,
            CatalogSource,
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
                            "components" => Ok(GeneratedField::Components),
                            "database" => Ok(GeneratedField::Database),
                            "ingress" => Ok(GeneratedField::Ingress),
                            "preSwitchJob" | "pre_switch_job" => Ok(GeneratedField::PreSwitchJob),
                            "migrationCompatibility" | "migration_compatibility" => Ok(GeneratedField::MigrationCompatibility),
                            "schemaVersion" | "schema_version" => Ok(GeneratedField::SchemaVersion),
                            "catalogSource" | "catalog_source" => Ok(GeneratedField::CatalogSource),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReleaseSpec;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ReleaseSpec")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReleaseSpec, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut components__ = None;
                let mut database__ = None;
                let mut ingress__ = None;
                let mut pre_switch_job__ = None;
                let mut migration_compatibility__ = None;
                let mut schema_version__ = None;
                let mut catalog_source__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Components => {
                            if components__.is_some() {
                                return Err(serde::de::Error::duplicate_field("components"));
                            }
                            components__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Database => {
                            if database__.is_some() {
                                return Err(serde::de::Error::duplicate_field("database"));
                            }
                            database__ = map_.next_value()?;
                        }
                        GeneratedField::Ingress => {
                            if ingress__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ingress"));
                            }
                            ingress__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PreSwitchJob => {
                            if pre_switch_job__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preSwitchJob"));
                            }
                            pre_switch_job__ = map_.next_value()?;
                        }
                        GeneratedField::MigrationCompatibility => {
                            if migration_compatibility__.is_some() {
                                return Err(serde::de::Error::duplicate_field("migrationCompatibility"));
                            }
                            migration_compatibility__ = Some(map_.next_value::<MigrationCompatibility>()? as i32);
                        }
                        GeneratedField::SchemaVersion => {
                            if schema_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("schemaVersion"));
                            }
                            schema_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CatalogSource => {
                            if catalog_source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("catalogSource"));
                            }
                            catalog_source__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReleaseSpec {
                    components: components__.unwrap_or_default(),
                    database: database__,
                    ingress: ingress__.unwrap_or_default(),
                    pre_switch_job: pre_switch_job__,
                    migration_compatibility: migration_compatibility__.unwrap_or_default(),
                    schema_version: schema_version__.unwrap_or_default(),
                    catalog_source: catalog_source__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ReleaseSpec", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RenewUpstreamTlsCertificateRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.enrollment_id.is_empty() {
            len += 1;
        }
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.principal_id.is_empty() {
            len += 1;
        }
        if !self.drive_id.is_empty() {
            len += 1;
        }
        if !self.csr_pem.is_empty() {
            len += 1;
        }
        if !self.csr_fingerprint.is_empty() {
            len += 1;
        }
        if !self.current_cert_serial.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.RenewUpstreamTLSCertificateRequest", len)?;
        if !self.enrollment_id.is_empty() {
            struct_ser.serialize_field("enrollment_id", &self.enrollment_id)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.principal_id.is_empty() {
            struct_ser.serialize_field("principal_id", &self.principal_id)?;
        }
        if !self.drive_id.is_empty() {
            struct_ser.serialize_field("drive_id", &self.drive_id)?;
        }
        if !self.csr_pem.is_empty() {
            struct_ser.serialize_field("csr_pem", &self.csr_pem)?;
        }
        if !self.csr_fingerprint.is_empty() {
            struct_ser.serialize_field("csr_fingerprint", &self.csr_fingerprint)?;
        }
        if !self.current_cert_serial.is_empty() {
            struct_ser.serialize_field("current_cert_serial", &self.current_cert_serial)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RenewUpstreamTlsCertificateRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "enrollment_id",
            "enrollmentId",
            "node_id",
            "nodeId",
            "principal_id",
            "principalId",
            "drive_id",
            "driveId",
            "csr_pem",
            "csrPem",
            "csr_fingerprint",
            "csrFingerprint",
            "current_cert_serial",
            "currentCertSerial",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EnrollmentId,
            NodeId,
            PrincipalId,
            DriveId,
            CsrPem,
            CsrFingerprint,
            CurrentCertSerial,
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
                            "enrollmentId" | "enrollment_id" => Ok(GeneratedField::EnrollmentId),
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "principalId" | "principal_id" => Ok(GeneratedField::PrincipalId),
                            "driveId" | "drive_id" => Ok(GeneratedField::DriveId),
                            "csrPem" | "csr_pem" => Ok(GeneratedField::CsrPem),
                            "csrFingerprint" | "csr_fingerprint" => Ok(GeneratedField::CsrFingerprint),
                            "currentCertSerial" | "current_cert_serial" => Ok(GeneratedField::CurrentCertSerial),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RenewUpstreamTlsCertificateRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.RenewUpstreamTLSCertificateRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RenewUpstreamTlsCertificateRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut enrollment_id__ = None;
                let mut node_id__ = None;
                let mut principal_id__ = None;
                let mut drive_id__ = None;
                let mut csr_pem__ = None;
                let mut csr_fingerprint__ = None;
                let mut current_cert_serial__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EnrollmentId => {
                            if enrollment_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enrollmentId"));
                            }
                            enrollment_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeId => {
                            if node_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeId"));
                            }
                            node_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PrincipalId => {
                            if principal_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principalId"));
                            }
                            principal_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DriveId => {
                            if drive_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("driveId"));
                            }
                            drive_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CsrPem => {
                            if csr_pem__.is_some() {
                                return Err(serde::de::Error::duplicate_field("csrPem"));
                            }
                            csr_pem__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CsrFingerprint => {
                            if csr_fingerprint__.is_some() {
                                return Err(serde::de::Error::duplicate_field("csrFingerprint"));
                            }
                            csr_fingerprint__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentCertSerial => {
                            if current_cert_serial__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentCertSerial"));
                            }
                            current_cert_serial__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RenewUpstreamTlsCertificateRequest {
                    enrollment_id: enrollment_id__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    principal_id: principal_id__.unwrap_or_default(),
                    drive_id: drive_id__.unwrap_or_default(),
                    csr_pem: csr_pem__.unwrap_or_default(),
                    csr_fingerprint: csr_fingerprint__.unwrap_or_default(),
                    current_cert_serial: current_cert_serial__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.RenewUpstreamTLSCertificateRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RenewUpstreamTlsCertificateResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.enrollment_id.is_empty() {
            len += 1;
        }
        if self.status != 0 {
            len += 1;
        }
        if self.certificate.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.RenewUpstreamTLSCertificateResponse", len)?;
        if !self.enrollment_id.is_empty() {
            struct_ser.serialize_field("enrollment_id", &self.enrollment_id)?;
        }
        if self.status != 0 {
            let v = UpstreamTlsEnrollmentStatus::try_from(self.status)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.status)))?;
            struct_ser.serialize_field("status", &v)?;
        }
        if let Some(v) = self.certificate.as_ref() {
            struct_ser.serialize_field("certificate", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RenewUpstreamTlsCertificateResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "enrollment_id",
            "enrollmentId",
            "status",
            "certificate",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EnrollmentId,
            Status,
            Certificate,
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
                            "enrollmentId" | "enrollment_id" => Ok(GeneratedField::EnrollmentId),
                            "status" => Ok(GeneratedField::Status),
                            "certificate" => Ok(GeneratedField::Certificate),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RenewUpstreamTlsCertificateResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.RenewUpstreamTLSCertificateResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RenewUpstreamTlsCertificateResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut enrollment_id__ = None;
                let mut status__ = None;
                let mut certificate__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EnrollmentId => {
                            if enrollment_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enrollmentId"));
                            }
                            enrollment_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value::<UpstreamTlsEnrollmentStatus>()? as i32);
                        }
                        GeneratedField::Certificate => {
                            if certificate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("certificate"));
                            }
                            certificate__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RenewUpstreamTlsCertificateResponse {
                    enrollment_id: enrollment_id__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    certificate: certificate__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.RenewUpstreamTLSCertificateResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ResourceLimits {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.cores != 0 {
            len += 1;
        }
        if self.memory_mib != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.ResourceLimits", len)?;
        if self.cores != 0 {
            struct_ser.serialize_field("cores", &self.cores)?;
        }
        if self.memory_mib != 0 {
            struct_ser.serialize_field("memory_mib", &self.memory_mib)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ResourceLimits {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "cores",
            "memory_mib",
            "memoryMib",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Cores,
            MemoryMib,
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
                            "cores" => Ok(GeneratedField::Cores),
                            "memoryMib" | "memory_mib" => Ok(GeneratedField::MemoryMib),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ResourceLimits;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.ResourceLimits")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ResourceLimits, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut cores__ = None;
                let mut memory_mib__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Cores => {
                            if cores__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cores"));
                            }
                            cores__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MemoryMib => {
                            if memory_mib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memoryMib"));
                            }
                            memory_mib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ResourceLimits {
                    cores: cores__.unwrap_or_default(),
                    memory_mib: memory_mib__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.ResourceLimits", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RestoreDatabaseRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.expected_generation != 0 {
            len += 1;
        }
        if !self.backup_id.is_empty() {
            len += 1;
        }
        if !self.target_name.is_empty() {
            len += 1;
        }
        if self.target_storage_gib != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.RestoreDatabaseRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.expected_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_generation", ToString::to_string(&self.expected_generation).as_str())?;
        }
        if !self.backup_id.is_empty() {
            struct_ser.serialize_field("backup_id", &self.backup_id)?;
        }
        if !self.target_name.is_empty() {
            struct_ser.serialize_field("target_name", &self.target_name)?;
        }
        if self.target_storage_gib != 0 {
            struct_ser.serialize_field("target_storage_gib", &self.target_storage_gib)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RestoreDatabaseRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "expected_generation",
            "expectedGeneration",
            "backup_id",
            "backupId",
            "target_name",
            "targetName",
            "target_storage_gib",
            "targetStorageGib",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            ExpectedGeneration,
            BackupId,
            TargetName,
            TargetStorageGib,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "expectedGeneration" | "expected_generation" => Ok(GeneratedField::ExpectedGeneration),
                            "backupId" | "backup_id" => Ok(GeneratedField::BackupId),
                            "targetName" | "target_name" => Ok(GeneratedField::TargetName),
                            "targetStorageGib" | "target_storage_gib" => Ok(GeneratedField::TargetStorageGib),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RestoreDatabaseRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.RestoreDatabaseRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RestoreDatabaseRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut expected_generation__ = None;
                let mut backup_id__ = None;
                let mut target_name__ = None;
                let mut target_storage_gib__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedGeneration => {
                            if expected_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedGeneration"));
                            }
                            expected_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::BackupId => {
                            if backup_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backupId"));
                            }
                            backup_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetName => {
                            if target_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetName"));
                            }
                            target_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetStorageGib => {
                            if target_storage_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetStorageGib"));
                            }
                            target_storage_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RestoreDatabaseRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    expected_generation: expected_generation__.unwrap_or_default(),
                    backup_id: backup_id__.unwrap_or_default(),
                    target_name: target_name__.unwrap_or_default(),
                    target_storage_gib: target_storage_gib__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.RestoreDatabaseRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RollbackRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.expected_generation != 0 {
            len += 1;
        }
        if !self.revision_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.RollbackRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.expected_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_generation", ToString::to_string(&self.expected_generation).as_str())?;
        }
        if !self.revision_id.is_empty() {
            struct_ser.serialize_field("revision_id", &self.revision_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RollbackRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "expected_generation",
            "expectedGeneration",
            "revision_id",
            "revisionId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            ExpectedGeneration,
            RevisionId,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "expectedGeneration" | "expected_generation" => Ok(GeneratedField::ExpectedGeneration),
                            "revisionId" | "revision_id" => Ok(GeneratedField::RevisionId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RollbackRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.RollbackRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RollbackRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut expected_generation__ = None;
                let mut revision_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedGeneration => {
                            if expected_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedGeneration"));
                            }
                            expected_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RevisionId => {
                            if revision_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revisionId"));
                            }
                            revision_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RollbackRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    expected_generation: expected_generation__.unwrap_or_default(),
                    revision_id: revision_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.RollbackRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RolloutRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.expected_generation != 0 {
            len += 1;
        }
        if self.release.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.RolloutRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.expected_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_generation", ToString::to_string(&self.expected_generation).as_str())?;
        }
        if let Some(v) = self.release.as_ref() {
            struct_ser.serialize_field("release", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RolloutRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "expected_generation",
            "expectedGeneration",
            "release",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            ExpectedGeneration,
            Release,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "expectedGeneration" | "expected_generation" => Ok(GeneratedField::ExpectedGeneration),
                            "release" => Ok(GeneratedField::Release),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RolloutRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.RolloutRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RolloutRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut expected_generation__ = None;
                let mut release__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedGeneration => {
                            if expected_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedGeneration"));
                            }
                            expected_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Release => {
                            if release__.is_some() {
                                return Err(serde::de::Error::duplicate_field("release"));
                            }
                            release__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RolloutRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    expected_generation: expected_generation__.unwrap_or_default(),
                    release: release__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.RolloutRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RotateDatabaseCredentialsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.expected_generation != 0 {
            len += 1;
        }
        if !self.credential_version.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.RotateDatabaseCredentialsRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.expected_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_generation", ToString::to_string(&self.expected_generation).as_str())?;
        }
        if !self.credential_version.is_empty() {
            struct_ser.serialize_field("credential_version", &self.credential_version)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RotateDatabaseCredentialsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "expected_generation",
            "expectedGeneration",
            "credential_version",
            "credentialVersion",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            ExpectedGeneration,
            CredentialVersion,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "expectedGeneration" | "expected_generation" => Ok(GeneratedField::ExpectedGeneration),
                            "credentialVersion" | "credential_version" => Ok(GeneratedField::CredentialVersion),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RotateDatabaseCredentialsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.RotateDatabaseCredentialsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RotateDatabaseCredentialsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut expected_generation__ = None;
                let mut credential_version__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedGeneration => {
                            if expected_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedGeneration"));
                            }
                            expected_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CredentialVersion => {
                            if credential_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialVersion"));
                            }
                            credential_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RotateDatabaseCredentialsRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    expected_generation: expected_generation__.unwrap_or_default(),
                    credential_version: credential_version__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.RotateDatabaseCredentialsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RunOneShotJobRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.expected_generation != 0 {
            len += 1;
        }
        if self.purpose != 0 {
            len += 1;
        }
        if self.job.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.RunOneShotJobRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.expected_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_generation", ToString::to_string(&self.expected_generation).as_str())?;
        }
        if self.purpose != 0 {
            let v = OneShotJobPurpose::try_from(self.purpose)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.purpose)))?;
            struct_ser.serialize_field("purpose", &v)?;
        }
        if let Some(v) = self.job.as_ref() {
            struct_ser.serialize_field("job", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RunOneShotJobRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "expected_generation",
            "expectedGeneration",
            "purpose",
            "job",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            ExpectedGeneration,
            Purpose,
            Job,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "expectedGeneration" | "expected_generation" => Ok(GeneratedField::ExpectedGeneration),
                            "purpose" => Ok(GeneratedField::Purpose),
                            "job" => Ok(GeneratedField::Job),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RunOneShotJobRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.RunOneShotJobRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RunOneShotJobRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut expected_generation__ = None;
                let mut purpose__ = None;
                let mut job__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedGeneration => {
                            if expected_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedGeneration"));
                            }
                            expected_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Purpose => {
                            if purpose__.is_some() {
                                return Err(serde::de::Error::duplicate_field("purpose"));
                            }
                            purpose__ = Some(map_.next_value::<OneShotJobPurpose>()? as i32);
                        }
                        GeneratedField::Job => {
                            if job__.is_some() {
                                return Err(serde::de::Error::duplicate_field("job"));
                            }
                            job__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RunOneShotJobRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    expected_generation: expected_generation__.unwrap_or_default(),
                    purpose: purpose__.unwrap_or_default(),
                    job: job__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.RunOneShotJobRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SecretFileRef {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.filename.is_empty() {
            len += 1;
        }
        if !self.ref_id.is_empty() {
            len += 1;
        }
        if !self.version.is_empty() {
            len += 1;
        }
        if self.mode != 0 {
            len += 1;
        }
        if self.uid != 0 {
            len += 1;
        }
        if self.gid != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.SecretFileRef", len)?;
        if !self.filename.is_empty() {
            struct_ser.serialize_field("filename", &self.filename)?;
        }
        if !self.ref_id.is_empty() {
            struct_ser.serialize_field("ref_id", &self.ref_id)?;
        }
        if !self.version.is_empty() {
            struct_ser.serialize_field("version", &self.version)?;
        }
        if self.mode != 0 {
            struct_ser.serialize_field("mode", &self.mode)?;
        }
        if self.uid != 0 {
            struct_ser.serialize_field("uid", &self.uid)?;
        }
        if self.gid != 0 {
            struct_ser.serialize_field("gid", &self.gid)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SecretFileRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "filename",
            "ref_id",
            "refId",
            "version",
            "mode",
            "uid",
            "gid",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Filename,
            RefId,
            Version,
            Mode,
            Uid,
            Gid,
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
                            "filename" => Ok(GeneratedField::Filename),
                            "refId" | "ref_id" => Ok(GeneratedField::RefId),
                            "version" => Ok(GeneratedField::Version),
                            "mode" => Ok(GeneratedField::Mode),
                            "uid" => Ok(GeneratedField::Uid),
                            "gid" => Ok(GeneratedField::Gid),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SecretFileRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.SecretFileRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SecretFileRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut filename__ = None;
                let mut ref_id__ = None;
                let mut version__ = None;
                let mut mode__ = None;
                let mut uid__ = None;
                let mut gid__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Filename => {
                            if filename__.is_some() {
                                return Err(serde::de::Error::duplicate_field("filename"));
                            }
                            filename__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RefId => {
                            if ref_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("refId"));
                            }
                            ref_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Version => {
                            if version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("version"));
                            }
                            version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Mode => {
                            if mode__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mode"));
                            }
                            mode__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Uid => {
                            if uid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uid"));
                            }
                            uid__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Gid => {
                            if gid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gid"));
                            }
                            gid__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SecretFileRef {
                    filename: filename__.unwrap_or_default(),
                    ref_id: ref_id__.unwrap_or_default(),
                    version: version__.unwrap_or_default(),
                    mode: mode__.unwrap_or_default(),
                    uid: uid__.unwrap_or_default(),
                    gid: gid__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.SecretFileRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SignUpstreamTlsEnrollmentCsrRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.enrollment_token.is_empty() {
            len += 1;
        }
        if !self.enrollment_id.is_empty() {
            len += 1;
        }
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.principal_id.is_empty() {
            len += 1;
        }
        if !self.drive_id.is_empty() {
            len += 1;
        }
        if !self.csr_pem.is_empty() {
            len += 1;
        }
        if !self.csr_fingerprint.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.SignUpstreamTLSEnrollmentCSRRequest", len)?;
        if !self.enrollment_token.is_empty() {
            struct_ser.serialize_field("enrollment_token", &self.enrollment_token)?;
        }
        if !self.enrollment_id.is_empty() {
            struct_ser.serialize_field("enrollment_id", &self.enrollment_id)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.principal_id.is_empty() {
            struct_ser.serialize_field("principal_id", &self.principal_id)?;
        }
        if !self.drive_id.is_empty() {
            struct_ser.serialize_field("drive_id", &self.drive_id)?;
        }
        if !self.csr_pem.is_empty() {
            struct_ser.serialize_field("csr_pem", &self.csr_pem)?;
        }
        if !self.csr_fingerprint.is_empty() {
            struct_ser.serialize_field("csr_fingerprint", &self.csr_fingerprint)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SignUpstreamTlsEnrollmentCsrRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "enrollment_token",
            "enrollmentToken",
            "enrollment_id",
            "enrollmentId",
            "node_id",
            "nodeId",
            "principal_id",
            "principalId",
            "drive_id",
            "driveId",
            "csr_pem",
            "csrPem",
            "csr_fingerprint",
            "csrFingerprint",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EnrollmentToken,
            EnrollmentId,
            NodeId,
            PrincipalId,
            DriveId,
            CsrPem,
            CsrFingerprint,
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
                            "enrollmentToken" | "enrollment_token" => Ok(GeneratedField::EnrollmentToken),
                            "enrollmentId" | "enrollment_id" => Ok(GeneratedField::EnrollmentId),
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "principalId" | "principal_id" => Ok(GeneratedField::PrincipalId),
                            "driveId" | "drive_id" => Ok(GeneratedField::DriveId),
                            "csrPem" | "csr_pem" => Ok(GeneratedField::CsrPem),
                            "csrFingerprint" | "csr_fingerprint" => Ok(GeneratedField::CsrFingerprint),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SignUpstreamTlsEnrollmentCsrRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.SignUpstreamTLSEnrollmentCSRRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SignUpstreamTlsEnrollmentCsrRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut enrollment_token__ = None;
                let mut enrollment_id__ = None;
                let mut node_id__ = None;
                let mut principal_id__ = None;
                let mut drive_id__ = None;
                let mut csr_pem__ = None;
                let mut csr_fingerprint__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EnrollmentToken => {
                            if enrollment_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enrollmentToken"));
                            }
                            enrollment_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EnrollmentId => {
                            if enrollment_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enrollmentId"));
                            }
                            enrollment_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeId => {
                            if node_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeId"));
                            }
                            node_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PrincipalId => {
                            if principal_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principalId"));
                            }
                            principal_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DriveId => {
                            if drive_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("driveId"));
                            }
                            drive_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CsrPem => {
                            if csr_pem__.is_some() {
                                return Err(serde::de::Error::duplicate_field("csrPem"));
                            }
                            csr_pem__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CsrFingerprint => {
                            if csr_fingerprint__.is_some() {
                                return Err(serde::de::Error::duplicate_field("csrFingerprint"));
                            }
                            csr_fingerprint__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SignUpstreamTlsEnrollmentCsrRequest {
                    enrollment_token: enrollment_token__.unwrap_or_default(),
                    enrollment_id: enrollment_id__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    principal_id: principal_id__.unwrap_or_default(),
                    drive_id: drive_id__.unwrap_or_default(),
                    csr_pem: csr_pem__.unwrap_or_default(),
                    csr_fingerprint: csr_fingerprint__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.SignUpstreamTLSEnrollmentCSRRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SignUpstreamTlsEnrollmentCsrResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.enrollment_id.is_empty() {
            len += 1;
        }
        if self.status != 0 {
            len += 1;
        }
        if self.certificate.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.SignUpstreamTLSEnrollmentCSRResponse", len)?;
        if !self.enrollment_id.is_empty() {
            struct_ser.serialize_field("enrollment_id", &self.enrollment_id)?;
        }
        if self.status != 0 {
            let v = UpstreamTlsEnrollmentStatus::try_from(self.status)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.status)))?;
            struct_ser.serialize_field("status", &v)?;
        }
        if let Some(v) = self.certificate.as_ref() {
            struct_ser.serialize_field("certificate", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SignUpstreamTlsEnrollmentCsrResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "enrollment_id",
            "enrollmentId",
            "status",
            "certificate",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EnrollmentId,
            Status,
            Certificate,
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
                            "enrollmentId" | "enrollment_id" => Ok(GeneratedField::EnrollmentId),
                            "status" => Ok(GeneratedField::Status),
                            "certificate" => Ok(GeneratedField::Certificate),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SignUpstreamTlsEnrollmentCsrResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.SignUpstreamTLSEnrollmentCSRResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SignUpstreamTlsEnrollmentCsrResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut enrollment_id__ = None;
                let mut status__ = None;
                let mut certificate__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EnrollmentId => {
                            if enrollment_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enrollmentId"));
                            }
                            enrollment_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value::<UpstreamTlsEnrollmentStatus>()? as i32);
                        }
                        GeneratedField::Certificate => {
                            if certificate__.is_some() {
                                return Err(serde::de::Error::duplicate_field("certificate"));
                            }
                            certificate__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SignUpstreamTlsEnrollmentCsrResponse {
                    enrollment_id: enrollment_id__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    certificate: certificate__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.SignUpstreamTLSEnrollmentCSRResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StarportError {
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
        if !self.message.is_empty() {
            len += 1;
        }
        if !self.field.is_empty() {
            len += 1;
        }
        if self.current_generation != 0 {
            len += 1;
        }
        if !self.operation_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.StarportError", len)?;
        if self.code != 0 {
            let v = StarportErrorCode::try_from(self.code)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.code)))?;
            struct_ser.serialize_field("code", &v)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if !self.field.is_empty() {
            struct_ser.serialize_field("field", &self.field)?;
        }
        if self.current_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("current_generation", ToString::to_string(&self.current_generation).as_str())?;
        }
        if !self.operation_id.is_empty() {
            struct_ser.serialize_field("operation_id", &self.operation_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StarportError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "message",
            "field",
            "current_generation",
            "currentGeneration",
            "operation_id",
            "operationId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            Message,
            Field,
            CurrentGeneration,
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
                            "code" => Ok(GeneratedField::Code),
                            "message" => Ok(GeneratedField::Message),
                            "field" => Ok(GeneratedField::Field),
                            "currentGeneration" | "current_generation" => Ok(GeneratedField::CurrentGeneration),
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
            type Value = StarportError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.StarportError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StarportError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut message__ = None;
                let mut field__ = None;
                let mut current_generation__ = None;
                let mut operation_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value::<StarportErrorCode>()? as i32);
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Field => {
                            if field__.is_some() {
                                return Err(serde::de::Error::duplicate_field("field"));
                            }
                            field__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentGeneration => {
                            if current_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentGeneration"));
                            }
                            current_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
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
                Ok(StarportError {
                    code: code__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    field: field__.unwrap_or_default(),
                    current_generation: current_generation__.unwrap_or_default(),
                    operation_id: operation_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.StarportError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StarportErrorCode {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "STARPORT_ERROR_CODE_UNSPECIFIED",
            Self::InvalidArgument => "STARPORT_ERROR_CODE_INVALID_ARGUMENT",
            Self::Unauthenticated => "STARPORT_ERROR_CODE_UNAUTHENTICATED",
            Self::PermissionDenied => "STARPORT_ERROR_CODE_PERMISSION_DENIED",
            Self::NotFound => "STARPORT_ERROR_CODE_NOT_FOUND",
            Self::AlreadyExists => "STARPORT_ERROR_CODE_ALREADY_EXISTS",
            Self::IdempotencyConflict => "STARPORT_ERROR_CODE_IDEMPOTENCY_CONFLICT",
            Self::StaleGeneration => "STARPORT_ERROR_CODE_STALE_GENERATION",
            Self::OperationInProgress => "STARPORT_ERROR_CODE_OPERATION_IN_PROGRESS",
            Self::RollbackBlocked => "STARPORT_ERROR_CODE_ROLLBACK_BLOCKED",
            Self::SingleWriterConflict => "STARPORT_ERROR_CODE_SINGLE_WRITER_CONFLICT",
            Self::MigrationOutcomeUnknown => "STARPORT_ERROR_CODE_MIGRATION_OUTCOME_UNKNOWN",
            Self::ExposureUnsupported => "STARPORT_ERROR_CODE_EXPOSURE_UNSUPPORTED",
            Self::RouteReadbackMismatch => "STARPORT_ERROR_CODE_ROUTE_READBACK_MISMATCH",
            Self::Internal => "STARPORT_ERROR_CODE_INTERNAL",
            Self::Unavailable => "STARPORT_ERROR_CODE_UNAVAILABLE",
            Self::MigrationNotAutomatic => "STARPORT_ERROR_CODE_MIGRATION_NOT_AUTOMATIC",
            Self::ComponentNotReady => "STARPORT_ERROR_CODE_COMPONENT_NOT_READY",
            Self::JobFailed => "STARPORT_ERROR_CODE_JOB_FAILED",
            Self::SecretsMissing => "STARPORT_ERROR_CODE_SECRETS_MISSING",
            Self::InstallationUninstalled => "STARPORT_ERROR_CODE_INSTALLATION_UNINSTALLED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for StarportErrorCode {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "STARPORT_ERROR_CODE_UNSPECIFIED",
            "STARPORT_ERROR_CODE_INVALID_ARGUMENT",
            "STARPORT_ERROR_CODE_UNAUTHENTICATED",
            "STARPORT_ERROR_CODE_PERMISSION_DENIED",
            "STARPORT_ERROR_CODE_NOT_FOUND",
            "STARPORT_ERROR_CODE_ALREADY_EXISTS",
            "STARPORT_ERROR_CODE_IDEMPOTENCY_CONFLICT",
            "STARPORT_ERROR_CODE_STALE_GENERATION",
            "STARPORT_ERROR_CODE_OPERATION_IN_PROGRESS",
            "STARPORT_ERROR_CODE_ROLLBACK_BLOCKED",
            "STARPORT_ERROR_CODE_SINGLE_WRITER_CONFLICT",
            "STARPORT_ERROR_CODE_MIGRATION_OUTCOME_UNKNOWN",
            "STARPORT_ERROR_CODE_EXPOSURE_UNSUPPORTED",
            "STARPORT_ERROR_CODE_ROUTE_READBACK_MISMATCH",
            "STARPORT_ERROR_CODE_INTERNAL",
            "STARPORT_ERROR_CODE_UNAVAILABLE",
            "STARPORT_ERROR_CODE_MIGRATION_NOT_AUTOMATIC",
            "STARPORT_ERROR_CODE_COMPONENT_NOT_READY",
            "STARPORT_ERROR_CODE_JOB_FAILED",
            "STARPORT_ERROR_CODE_SECRETS_MISSING",
            "STARPORT_ERROR_CODE_INSTALLATION_UNINSTALLED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StarportErrorCode;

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
                    "STARPORT_ERROR_CODE_UNSPECIFIED" => Ok(StarportErrorCode::Unspecified),
                    "STARPORT_ERROR_CODE_INVALID_ARGUMENT" => Ok(StarportErrorCode::InvalidArgument),
                    "STARPORT_ERROR_CODE_UNAUTHENTICATED" => Ok(StarportErrorCode::Unauthenticated),
                    "STARPORT_ERROR_CODE_PERMISSION_DENIED" => Ok(StarportErrorCode::PermissionDenied),
                    "STARPORT_ERROR_CODE_NOT_FOUND" => Ok(StarportErrorCode::NotFound),
                    "STARPORT_ERROR_CODE_ALREADY_EXISTS" => Ok(StarportErrorCode::AlreadyExists),
                    "STARPORT_ERROR_CODE_IDEMPOTENCY_CONFLICT" => Ok(StarportErrorCode::IdempotencyConflict),
                    "STARPORT_ERROR_CODE_STALE_GENERATION" => Ok(StarportErrorCode::StaleGeneration),
                    "STARPORT_ERROR_CODE_OPERATION_IN_PROGRESS" => Ok(StarportErrorCode::OperationInProgress),
                    "STARPORT_ERROR_CODE_ROLLBACK_BLOCKED" => Ok(StarportErrorCode::RollbackBlocked),
                    "STARPORT_ERROR_CODE_SINGLE_WRITER_CONFLICT" => Ok(StarportErrorCode::SingleWriterConflict),
                    "STARPORT_ERROR_CODE_MIGRATION_OUTCOME_UNKNOWN" => Ok(StarportErrorCode::MigrationOutcomeUnknown),
                    "STARPORT_ERROR_CODE_EXPOSURE_UNSUPPORTED" => Ok(StarportErrorCode::ExposureUnsupported),
                    "STARPORT_ERROR_CODE_ROUTE_READBACK_MISMATCH" => Ok(StarportErrorCode::RouteReadbackMismatch),
                    "STARPORT_ERROR_CODE_INTERNAL" => Ok(StarportErrorCode::Internal),
                    "STARPORT_ERROR_CODE_UNAVAILABLE" => Ok(StarportErrorCode::Unavailable),
                    "STARPORT_ERROR_CODE_MIGRATION_NOT_AUTOMATIC" => Ok(StarportErrorCode::MigrationNotAutomatic),
                    "STARPORT_ERROR_CODE_COMPONENT_NOT_READY" => Ok(StarportErrorCode::ComponentNotReady),
                    "STARPORT_ERROR_CODE_JOB_FAILED" => Ok(StarportErrorCode::JobFailed),
                    "STARPORT_ERROR_CODE_SECRETS_MISSING" => Ok(StarportErrorCode::SecretsMissing),
                    "STARPORT_ERROR_CODE_INSTALLATION_UNINSTALLED" => Ok(StarportErrorCode::InstallationUninstalled),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for StartInstallationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.expected_generation != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.StartInstallationRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.expected_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_generation", ToString::to_string(&self.expected_generation).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StartInstallationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "expected_generation",
            "expectedGeneration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            ExpectedGeneration,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "expectedGeneration" | "expected_generation" => Ok(GeneratedField::ExpectedGeneration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StartInstallationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.StartInstallationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StartInstallationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut expected_generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedGeneration => {
                            if expected_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedGeneration"));
                            }
                            expected_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(StartInstallationRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    expected_generation: expected_generation__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.StartInstallationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StopInstallationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.expected_generation != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.StopInstallationRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.expected_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_generation", ToString::to_string(&self.expected_generation).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StopInstallationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "expected_generation",
            "expectedGeneration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            ExpectedGeneration,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "expectedGeneration" | "expected_generation" => Ok(GeneratedField::ExpectedGeneration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StopInstallationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.StopInstallationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StopInstallationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut expected_generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedGeneration => {
                            if expected_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedGeneration"));
                            }
                            expected_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(StopInstallationRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    expected_generation: expected_generation__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.StopInstallationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UninstallInstallationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        if self.expected_generation != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.starport.v1.UninstallInstallationRequest", len)?;
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        if self.expected_generation != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_generation", ToString::to_string(&self.expected_generation).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UninstallInstallationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "idempotency_key",
            "idempotencyKey",
            "expected_generation",
            "expectedGeneration",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IdempotencyKey,
            ExpectedGeneration,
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
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            "expectedGeneration" | "expected_generation" => Ok(GeneratedField::ExpectedGeneration),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UninstallInstallationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.starport.v1.UninstallInstallationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UninstallInstallationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut idempotency_key__ = None;
                let mut expected_generation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedGeneration => {
                            if expected_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedGeneration"));
                            }
                            expected_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UninstallInstallationRequest {
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                    expected_generation: expected_generation__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.starport.v1.UninstallInstallationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpstreamTlsEnrollmentStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "UPSTREAM_TLS_ENROLLMENT_STATUS_UNSPECIFIED",
            Self::Pending => "UPSTREAM_TLS_ENROLLMENT_STATUS_PENDING",
            Self::Issued => "UPSTREAM_TLS_ENROLLMENT_STATUS_ISSUED",
            Self::Retired => "UPSTREAM_TLS_ENROLLMENT_STATUS_RETIRED",
            Self::UnknownOutcome => "UPSTREAM_TLS_ENROLLMENT_STATUS_UNKNOWN_OUTCOME",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for UpstreamTlsEnrollmentStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "UPSTREAM_TLS_ENROLLMENT_STATUS_UNSPECIFIED",
            "UPSTREAM_TLS_ENROLLMENT_STATUS_PENDING",
            "UPSTREAM_TLS_ENROLLMENT_STATUS_ISSUED",
            "UPSTREAM_TLS_ENROLLMENT_STATUS_RETIRED",
            "UPSTREAM_TLS_ENROLLMENT_STATUS_UNKNOWN_OUTCOME",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpstreamTlsEnrollmentStatus;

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
                    "UPSTREAM_TLS_ENROLLMENT_STATUS_UNSPECIFIED" => Ok(UpstreamTlsEnrollmentStatus::Unspecified),
                    "UPSTREAM_TLS_ENROLLMENT_STATUS_PENDING" => Ok(UpstreamTlsEnrollmentStatus::Pending),
                    "UPSTREAM_TLS_ENROLLMENT_STATUS_ISSUED" => Ok(UpstreamTlsEnrollmentStatus::Issued),
                    "UPSTREAM_TLS_ENROLLMENT_STATUS_RETIRED" => Ok(UpstreamTlsEnrollmentStatus::Retired),
                    "UPSTREAM_TLS_ENROLLMENT_STATUS_UNKNOWN_OUTCOME" => Ok(UpstreamTlsEnrollmentStatus::UnknownOutcome),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
