// @generated
impl serde::Serialize for ArtifactRef {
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
        if self.bytes != 0 {
            len += 1;
        }
        if !self.sha256.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ArtifactRef", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("bytes", ToString::to_string(&self.bytes).as_str())?;
        }
        if !self.sha256.is_empty() {
            struct_ser.serialize_field("sha256", &self.sha256)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ArtifactRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "bytes",
            "sha256",
            "url",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Bytes,
            Sha256,
            Url,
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
                            "bytes" => Ok(GeneratedField::Bytes),
                            "sha256" => Ok(GeneratedField::Sha256),
                            "url" => Ok(GeneratedField::Url),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ArtifactRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ArtifactRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ArtifactRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut bytes__ = None;
                let mut sha256__ = None;
                let mut url__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Bytes => {
                            if bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bytes"));
                            }
                            bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Sha256 => {
                            if sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha256"));
                            }
                            sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ArtifactRef {
                    name: name__.unwrap_or_default(),
                    bytes: bytes__.unwrap_or_default(),
                    sha256: sha256__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ArtifactRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloudPool {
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
        if !self.provider.is_empty() {
            len += 1;
        }
        if self.limits.is_some() {
            len += 1;
        }
        if self.max_concurrent != 0 {
            len += 1;
        }
        if self.max_job_minutes != 0 {
            len += 1;
        }
        if self.max_queue_minutes != 0 {
            len += 1;
        }
        if self.running != 0 {
            len += 1;
        }
        if self.pending != 0 {
            len += 1;
        }
        if self.paused {
            len += 1;
        }
        if self.healthy {
            len += 1;
        }
        if self.brokered {
            len += 1;
        }
        if self.estimated_spend_today != 0. {
            len += 1;
        }
        if !self.currency.is_empty() {
            len += 1;
        }
        if self.daily_budget != 0. {
            len += 1;
        }
        if !self.unfit_profiles.is_empty() {
            len += 1;
        }
        if !self.device_classes.is_empty() {
            len += 1;
        }
        if !self.architectures.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.region.is_empty() {
            len += 1;
        }
        if !self.queue.is_empty() {
            len += 1;
        }
        if !self.execution_role.is_empty() {
            len += 1;
        }
        if !self.job_role.is_empty() {
            len += 1;
        }
        if !self.bucket.is_empty() {
            len += 1;
        }
        if self.last_check.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloudPool", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if let Some(v) = self.limits.as_ref() {
            struct_ser.serialize_field("limits", v)?;
        }
        if self.max_concurrent != 0 {
            struct_ser.serialize_field("max_concurrent", &self.max_concurrent)?;
        }
        if self.max_job_minutes != 0 {
            struct_ser.serialize_field("max_job_minutes", &self.max_job_minutes)?;
        }
        if self.max_queue_minutes != 0 {
            struct_ser.serialize_field("max_queue_minutes", &self.max_queue_minutes)?;
        }
        if self.running != 0 {
            struct_ser.serialize_field("running", &self.running)?;
        }
        if self.pending != 0 {
            struct_ser.serialize_field("pending", &self.pending)?;
        }
        if self.paused {
            struct_ser.serialize_field("paused", &self.paused)?;
        }
        if self.healthy {
            struct_ser.serialize_field("healthy", &self.healthy)?;
        }
        if self.brokered {
            struct_ser.serialize_field("brokered", &self.brokered)?;
        }
        if self.estimated_spend_today != 0. {
            struct_ser.serialize_field("estimated_spend_today", &self.estimated_spend_today)?;
        }
        if !self.currency.is_empty() {
            struct_ser.serialize_field("currency", &self.currency)?;
        }
        if self.daily_budget != 0. {
            struct_ser.serialize_field("daily_budget", &self.daily_budget)?;
        }
        if !self.unfit_profiles.is_empty() {
            struct_ser.serialize_field("unfit_profiles", &self.unfit_profiles)?;
        }
        if !self.device_classes.is_empty() {
            struct_ser.serialize_field("device_classes", &self.device_classes)?;
        }
        if !self.architectures.is_empty() {
            struct_ser.serialize_field("architectures", &self.architectures)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.region.is_empty() {
            struct_ser.serialize_field("region", &self.region)?;
        }
        if !self.queue.is_empty() {
            struct_ser.serialize_field("queue", &self.queue)?;
        }
        if !self.execution_role.is_empty() {
            struct_ser.serialize_field("execution_role", &self.execution_role)?;
        }
        if !self.job_role.is_empty() {
            struct_ser.serialize_field("job_role", &self.job_role)?;
        }
        if !self.bucket.is_empty() {
            struct_ser.serialize_field("bucket", &self.bucket)?;
        }
        if let Some(v) = self.last_check.as_ref() {
            struct_ser.serialize_field("last_check", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloudPool {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "provider",
            "limits",
            "max_concurrent",
            "maxConcurrent",
            "max_job_minutes",
            "maxJobMinutes",
            "max_queue_minutes",
            "maxQueueMinutes",
            "running",
            "pending",
            "paused",
            "healthy",
            "brokered",
            "estimated_spend_today",
            "estimatedSpendToday",
            "currency",
            "daily_budget",
            "dailyBudget",
            "unfit_profiles",
            "unfitProfiles",
            "device_classes",
            "deviceClasses",
            "architectures",
            "account",
            "region",
            "queue",
            "execution_role",
            "executionRole",
            "job_role",
            "jobRole",
            "bucket",
            "last_check",
            "lastCheck",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Provider,
            Limits,
            MaxConcurrent,
            MaxJobMinutes,
            MaxQueueMinutes,
            Running,
            Pending,
            Paused,
            Healthy,
            Brokered,
            EstimatedSpendToday,
            Currency,
            DailyBudget,
            UnfitProfiles,
            DeviceClasses,
            Architectures,
            Account,
            Region,
            Queue,
            ExecutionRole,
            JobRole,
            Bucket,
            LastCheck,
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
                            "provider" => Ok(GeneratedField::Provider),
                            "limits" => Ok(GeneratedField::Limits),
                            "maxConcurrent" | "max_concurrent" => Ok(GeneratedField::MaxConcurrent),
                            "maxJobMinutes" | "max_job_minutes" => Ok(GeneratedField::MaxJobMinutes),
                            "maxQueueMinutes" | "max_queue_minutes" => Ok(GeneratedField::MaxQueueMinutes),
                            "running" => Ok(GeneratedField::Running),
                            "pending" => Ok(GeneratedField::Pending),
                            "paused" => Ok(GeneratedField::Paused),
                            "healthy" => Ok(GeneratedField::Healthy),
                            "brokered" => Ok(GeneratedField::Brokered),
                            "estimatedSpendToday" | "estimated_spend_today" => Ok(GeneratedField::EstimatedSpendToday),
                            "currency" => Ok(GeneratedField::Currency),
                            "dailyBudget" | "daily_budget" => Ok(GeneratedField::DailyBudget),
                            "unfitProfiles" | "unfit_profiles" => Ok(GeneratedField::UnfitProfiles),
                            "deviceClasses" | "device_classes" => Ok(GeneratedField::DeviceClasses),
                            "architectures" => Ok(GeneratedField::Architectures),
                            "account" => Ok(GeneratedField::Account),
                            "region" => Ok(GeneratedField::Region),
                            "queue" => Ok(GeneratedField::Queue),
                            "executionRole" | "execution_role" => Ok(GeneratedField::ExecutionRole),
                            "jobRole" | "job_role" => Ok(GeneratedField::JobRole),
                            "bucket" => Ok(GeneratedField::Bucket),
                            "lastCheck" | "last_check" => Ok(GeneratedField::LastCheck),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloudPool;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloudPool")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloudPool, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut provider__ = None;
                let mut limits__ = None;
                let mut max_concurrent__ = None;
                let mut max_job_minutes__ = None;
                let mut max_queue_minutes__ = None;
                let mut running__ = None;
                let mut pending__ = None;
                let mut paused__ = None;
                let mut healthy__ = None;
                let mut brokered__ = None;
                let mut estimated_spend_today__ = None;
                let mut currency__ = None;
                let mut daily_budget__ = None;
                let mut unfit_profiles__ = None;
                let mut device_classes__ = None;
                let mut architectures__ = None;
                let mut account__ = None;
                let mut region__ = None;
                let mut queue__ = None;
                let mut execution_role__ = None;
                let mut job_role__ = None;
                let mut bucket__ = None;
                let mut last_check__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Limits => {
                            if limits__.is_some() {
                                return Err(serde::de::Error::duplicate_field("limits"));
                            }
                            limits__ = map_.next_value()?;
                        }
                        GeneratedField::MaxConcurrent => {
                            if max_concurrent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxConcurrent"));
                            }
                            max_concurrent__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxJobMinutes => {
                            if max_job_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxJobMinutes"));
                            }
                            max_job_minutes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxQueueMinutes => {
                            if max_queue_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxQueueMinutes"));
                            }
                            max_queue_minutes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Running => {
                            if running__.is_some() {
                                return Err(serde::de::Error::duplicate_field("running"));
                            }
                            running__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Pending => {
                            if pending__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pending"));
                            }
                            pending__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Paused => {
                            if paused__.is_some() {
                                return Err(serde::de::Error::duplicate_field("paused"));
                            }
                            paused__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Healthy => {
                            if healthy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("healthy"));
                            }
                            healthy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Brokered => {
                            if brokered__.is_some() {
                                return Err(serde::de::Error::duplicate_field("brokered"));
                            }
                            brokered__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EstimatedSpendToday => {
                            if estimated_spend_today__.is_some() {
                                return Err(serde::de::Error::duplicate_field("estimatedSpendToday"));
                            }
                            estimated_spend_today__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Currency => {
                            if currency__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currency"));
                            }
                            currency__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DailyBudget => {
                            if daily_budget__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dailyBudget"));
                            }
                            daily_budget__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UnfitProfiles => {
                            if unfit_profiles__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unfitProfiles"));
                            }
                            unfit_profiles__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DeviceClasses => {
                            if device_classes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deviceClasses"));
                            }
                            device_classes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Architectures => {
                            if architectures__.is_some() {
                                return Err(serde::de::Error::duplicate_field("architectures"));
                            }
                            architectures__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Region => {
                            if region__.is_some() {
                                return Err(serde::de::Error::duplicate_field("region"));
                            }
                            region__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Queue => {
                            if queue__.is_some() {
                                return Err(serde::de::Error::duplicate_field("queue"));
                            }
                            queue__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExecutionRole => {
                            if execution_role__.is_some() {
                                return Err(serde::de::Error::duplicate_field("executionRole"));
                            }
                            execution_role__ = Some(map_.next_value()?);
                        }
                        GeneratedField::JobRole => {
                            if job_role__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobRole"));
                            }
                            job_role__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Bucket => {
                            if bucket__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bucket"));
                            }
                            bucket__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastCheck => {
                            if last_check__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastCheck"));
                            }
                            last_check__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloudPool {
                    name: name__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    limits: limits__,
                    max_concurrent: max_concurrent__.unwrap_or_default(),
                    max_job_minutes: max_job_minutes__.unwrap_or_default(),
                    max_queue_minutes: max_queue_minutes__.unwrap_or_default(),
                    running: running__.unwrap_or_default(),
                    pending: pending__.unwrap_or_default(),
                    paused: paused__.unwrap_or_default(),
                    healthy: healthy__.unwrap_or_default(),
                    brokered: brokered__.unwrap_or_default(),
                    estimated_spend_today: estimated_spend_today__.unwrap_or_default(),
                    currency: currency__.unwrap_or_default(),
                    daily_budget: daily_budget__.unwrap_or_default(),
                    unfit_profiles: unfit_profiles__.unwrap_or_default(),
                    device_classes: device_classes__.unwrap_or_default(),
                    architectures: architectures__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    region: region__.unwrap_or_default(),
                    queue: queue__.unwrap_or_default(),
                    execution_role: execution_role__.unwrap_or_default(),
                    job_role: job_role__.unwrap_or_default(),
                    bucket: bucket__.unwrap_or_default(),
                    last_check: last_check__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloudPool", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloudPoolCheck {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.pool.is_empty() {
            len += 1;
        }
        if self.healthy {
            len += 1;
        }
        if self.checked_at.is_some() {
            len += 1;
        }
        if !self.items.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloudPoolCheck", len)?;
        if !self.pool.is_empty() {
            struct_ser.serialize_field("pool", &self.pool)?;
        }
        if self.healthy {
            struct_ser.serialize_field("healthy", &self.healthy)?;
        }
        if let Some(v) = self.checked_at.as_ref() {
            struct_ser.serialize_field("checked_at", v)?;
        }
        if !self.items.is_empty() {
            struct_ser.serialize_field("items", &self.items)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloudPoolCheck {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "pool",
            "healthy",
            "checked_at",
            "checkedAt",
            "items",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Pool,
            Healthy,
            CheckedAt,
            Items,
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
                            "pool" => Ok(GeneratedField::Pool),
                            "healthy" => Ok(GeneratedField::Healthy),
                            "checkedAt" | "checked_at" => Ok(GeneratedField::CheckedAt),
                            "items" => Ok(GeneratedField::Items),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloudPoolCheck;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloudPoolCheck")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloudPoolCheck, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut pool__ = None;
                let mut healthy__ = None;
                let mut checked_at__ = None;
                let mut items__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Pool => {
                            if pool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pool"));
                            }
                            pool__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Healthy => {
                            if healthy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("healthy"));
                            }
                            healthy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CheckedAt => {
                            if checked_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("checkedAt"));
                            }
                            checked_at__ = map_.next_value()?;
                        }
                        GeneratedField::Items => {
                            if items__.is_some() {
                                return Err(serde::de::Error::duplicate_field("items"));
                            }
                            items__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloudPoolCheck {
                    pool: pool__.unwrap_or_default(),
                    healthy: healthy__.unwrap_or_default(),
                    checked_at: checked_at__,
                    items: items__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloudPoolCheck", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloudPoolCheckItem {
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
        if self.required {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.detail.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloudPoolCheckItem", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.required {
            struct_ser.serialize_field("required", &self.required)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.detail.is_empty() {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloudPoolCheckItem {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "required",
            "status",
            "detail",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Required,
            Status,
            Detail,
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
                            "required" => Ok(GeneratedField::Required),
                            "status" => Ok(GeneratedField::Status),
                            "detail" => Ok(GeneratedField::Detail),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloudPoolCheckItem;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloudPoolCheckItem")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloudPoolCheckItem, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut required__ = None;
                let mut status__ = None;
                let mut detail__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Required => {
                            if required__.is_some() {
                                return Err(serde::de::Error::duplicate_field("required"));
                            }
                            required__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloudPoolCheckItem {
                    name: name__.unwrap_or_default(),
                    required: required__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloudPoolCheckItem", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloudPoolLimits {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.vcpus != 0 {
            len += 1;
        }
        if self.memory_gib != 0 {
            len += 1;
        }
        if self.gpus != 0 {
            len += 1;
        }
        if self.disk_gib != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloudPoolLimits", len)?;
        if self.vcpus != 0 {
            struct_ser.serialize_field("vcpus", &self.vcpus)?;
        }
        if self.memory_gib != 0 {
            struct_ser.serialize_field("memory_gib", &self.memory_gib)?;
        }
        if self.gpus != 0 {
            struct_ser.serialize_field("gpus", &self.gpus)?;
        }
        if self.disk_gib != 0 {
            struct_ser.serialize_field("disk_gib", &self.disk_gib)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloudPoolLimits {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "vcpus",
            "memory_gib",
            "memoryGib",
            "gpus",
            "disk_gib",
            "diskGib",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Vcpus,
            MemoryGib,
            Gpus,
            DiskGib,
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
                            "vcpus" => Ok(GeneratedField::Vcpus),
                            "memoryGib" | "memory_gib" => Ok(GeneratedField::MemoryGib),
                            "gpus" => Ok(GeneratedField::Gpus),
                            "diskGib" | "disk_gib" => Ok(GeneratedField::DiskGib),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloudPoolLimits;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloudPoolLimits")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloudPoolLimits, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut vcpus__ = None;
                let mut memory_gib__ = None;
                let mut gpus__ = None;
                let mut disk_gib__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Vcpus => {
                            if vcpus__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vcpus"));
                            }
                            vcpus__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MemoryGib => {
                            if memory_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memoryGib"));
                            }
                            memory_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Gpus => {
                            if gpus__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gpus"));
                            }
                            gpus__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::DiskGib => {
                            if disk_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("diskGib"));
                            }
                            disk_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloudPoolLimits {
                    vcpus: vcpus__.unwrap_or_default(),
                    memory_gib: memory_gib__.unwrap_or_default(),
                    gpus: gpus__.unwrap_or_default(),
                    disk_gib: disk_gib__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloudPoolLimits", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloudProfileMisfit {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.profile.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloudProfileMisfit", len)?;
        if !self.profile.is_empty() {
            struct_ser.serialize_field("profile", &self.profile)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloudProfileMisfit {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "profile",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Profile,
            Reason,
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
                            "profile" => Ok(GeneratedField::Profile),
                            "reason" => Ok(GeneratedField::Reason),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloudProfileMisfit;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloudProfileMisfit")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloudProfileMisfit, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut profile__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Profile => {
                            if profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profile"));
                            }
                            profile__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloudProfileMisfit {
                    profile: profile__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloudProfileMisfit", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloudUsageRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.since.is_some() {
            len += 1;
        }
        if self.until.is_some() {
            len += 1;
        }
        if !self.pool.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloudUsageRequest", len)?;
        if let Some(v) = self.since.as_ref() {
            struct_ser.serialize_field("since", v)?;
        }
        if let Some(v) = self.until.as_ref() {
            struct_ser.serialize_field("until", v)?;
        }
        if !self.pool.is_empty() {
            struct_ser.serialize_field("pool", &self.pool)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloudUsageRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "since",
            "until",
            "pool",
            "owner",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Since,
            Until,
            Pool,
            Owner,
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
                            "since" => Ok(GeneratedField::Since),
                            "until" => Ok(GeneratedField::Until),
                            "pool" => Ok(GeneratedField::Pool),
                            "owner" => Ok(GeneratedField::Owner),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloudUsageRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloudUsageRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloudUsageRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut since__ = None;
                let mut until__ = None;
                let mut pool__ = None;
                let mut owner__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Since => {
                            if since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("since"));
                            }
                            since__ = map_.next_value()?;
                        }
                        GeneratedField::Until => {
                            if until__.is_some() {
                                return Err(serde::de::Error::duplicate_field("until"));
                            }
                            until__ = map_.next_value()?;
                        }
                        GeneratedField::Pool => {
                            if pool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pool"));
                            }
                            pool__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloudUsageRequest {
                    since: since__,
                    until: until__,
                    pool: pool__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloudUsageRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloudUsageResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.rows.is_empty() {
            len += 1;
        }
        if !self.totals.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloudUsageResponse", len)?;
        if !self.rows.is_empty() {
            struct_ser.serialize_field("rows", &self.rows)?;
        }
        if !self.totals.is_empty() {
            struct_ser.serialize_field("totals", &self.totals)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloudUsageResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "rows",
            "totals",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Rows,
            Totals,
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
                            "rows" => Ok(GeneratedField::Rows),
                            "totals" => Ok(GeneratedField::Totals),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloudUsageResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloudUsageResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloudUsageResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut rows__ = None;
                let mut totals__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Rows => {
                            if rows__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rows"));
                            }
                            rows__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Totals => {
                            if totals__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totals"));
                            }
                            totals__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloudUsageResponse {
                    rows: rows__.unwrap_or_default(),
                    totals: totals__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloudUsageResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloudUsageRow {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.job_id.is_empty() {
            len += 1;
        }
        if self.attempt != 0 {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.pool.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.provider_job_id.is_empty() {
            len += 1;
        }
        if self.vcpus_milli != 0 {
            len += 1;
        }
        if self.memory_mib != 0 {
            len += 1;
        }
        if self.gpus != 0 {
            len += 1;
        }
        if self.disk_gib != 0 {
            len += 1;
        }
        if !self.arch.is_empty() {
            len += 1;
        }
        if self.submitted_at.is_some() {
            len += 1;
        }
        if self.started_at.is_some() {
            len += 1;
        }
        if self.finished_at.is_some() {
            len += 1;
        }
        if self.billed_seconds != 0 {
            len += 1;
        }
        if !self.outcome.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if self.estimated_cost != 0. {
            len += 1;
        }
        if !self.currency.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloudUsageRow", len)?;
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if self.attempt != 0 {
            struct_ser.serialize_field("attempt", &self.attempt)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.pool.is_empty() {
            struct_ser.serialize_field("pool", &self.pool)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.provider_job_id.is_empty() {
            struct_ser.serialize_field("provider_job_id", &self.provider_job_id)?;
        }
        if self.vcpus_milli != 0 {
            struct_ser.serialize_field("vcpus_milli", &self.vcpus_milli)?;
        }
        if self.memory_mib != 0 {
            struct_ser.serialize_field("memory_mib", &self.memory_mib)?;
        }
        if self.gpus != 0 {
            struct_ser.serialize_field("gpus", &self.gpus)?;
        }
        if self.disk_gib != 0 {
            struct_ser.serialize_field("disk_gib", &self.disk_gib)?;
        }
        if !self.arch.is_empty() {
            struct_ser.serialize_field("arch", &self.arch)?;
        }
        if let Some(v) = self.submitted_at.as_ref() {
            struct_ser.serialize_field("submitted_at", v)?;
        }
        if let Some(v) = self.started_at.as_ref() {
            struct_ser.serialize_field("started_at", v)?;
        }
        if let Some(v) = self.finished_at.as_ref() {
            struct_ser.serialize_field("finished_at", v)?;
        }
        if self.billed_seconds != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("billed_seconds", ToString::to_string(&self.billed_seconds).as_str())?;
        }
        if !self.outcome.is_empty() {
            struct_ser.serialize_field("outcome", &self.outcome)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if self.estimated_cost != 0. {
            struct_ser.serialize_field("estimated_cost", &self.estimated_cost)?;
        }
        if !self.currency.is_empty() {
            struct_ser.serialize_field("currency", &self.currency)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloudUsageRow {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "job_id",
            "jobId",
            "attempt",
            "owner",
            "pool",
            "provider",
            "provider_job_id",
            "providerJobId",
            "vcpus_milli",
            "vcpusMilli",
            "memory_mib",
            "memoryMib",
            "gpus",
            "disk_gib",
            "diskGib",
            "arch",
            "submitted_at",
            "submittedAt",
            "started_at",
            "startedAt",
            "finished_at",
            "finishedAt",
            "billed_seconds",
            "billedSeconds",
            "outcome",
            "reason",
            "estimated_cost",
            "estimatedCost",
            "currency",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            JobId,
            Attempt,
            Owner,
            Pool,
            Provider,
            ProviderJobId,
            VcpusMilli,
            MemoryMib,
            Gpus,
            DiskGib,
            Arch,
            SubmittedAt,
            StartedAt,
            FinishedAt,
            BilledSeconds,
            Outcome,
            Reason,
            EstimatedCost,
            Currency,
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
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "attempt" => Ok(GeneratedField::Attempt),
                            "owner" => Ok(GeneratedField::Owner),
                            "pool" => Ok(GeneratedField::Pool),
                            "provider" => Ok(GeneratedField::Provider),
                            "providerJobId" | "provider_job_id" => Ok(GeneratedField::ProviderJobId),
                            "vcpusMilli" | "vcpus_milli" => Ok(GeneratedField::VcpusMilli),
                            "memoryMib" | "memory_mib" => Ok(GeneratedField::MemoryMib),
                            "gpus" => Ok(GeneratedField::Gpus),
                            "diskGib" | "disk_gib" => Ok(GeneratedField::DiskGib),
                            "arch" => Ok(GeneratedField::Arch),
                            "submittedAt" | "submitted_at" => Ok(GeneratedField::SubmittedAt),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
                            "finishedAt" | "finished_at" => Ok(GeneratedField::FinishedAt),
                            "billedSeconds" | "billed_seconds" => Ok(GeneratedField::BilledSeconds),
                            "outcome" => Ok(GeneratedField::Outcome),
                            "reason" => Ok(GeneratedField::Reason),
                            "estimatedCost" | "estimated_cost" => Ok(GeneratedField::EstimatedCost),
                            "currency" => Ok(GeneratedField::Currency),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloudUsageRow;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloudUsageRow")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloudUsageRow, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut job_id__ = None;
                let mut attempt__ = None;
                let mut owner__ = None;
                let mut pool__ = None;
                let mut provider__ = None;
                let mut provider_job_id__ = None;
                let mut vcpus_milli__ = None;
                let mut memory_mib__ = None;
                let mut gpus__ = None;
                let mut disk_gib__ = None;
                let mut arch__ = None;
                let mut submitted_at__ = None;
                let mut started_at__ = None;
                let mut finished_at__ = None;
                let mut billed_seconds__ = None;
                let mut outcome__ = None;
                let mut reason__ = None;
                let mut estimated_cost__ = None;
                let mut currency__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Attempt => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attempt"));
                            }
                            attempt__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Pool => {
                            if pool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pool"));
                            }
                            pool__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProviderJobId => {
                            if provider_job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("providerJobId"));
                            }
                            provider_job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VcpusMilli => {
                            if vcpus_milli__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vcpusMilli"));
                            }
                            vcpus_milli__ = 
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
                        GeneratedField::Gpus => {
                            if gpus__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gpus"));
                            }
                            gpus__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::DiskGib => {
                            if disk_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("diskGib"));
                            }
                            disk_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Arch => {
                            if arch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("arch"));
                            }
                            arch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SubmittedAt => {
                            if submitted_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("submittedAt"));
                            }
                            submitted_at__ = map_.next_value()?;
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
                        GeneratedField::BilledSeconds => {
                            if billed_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("billedSeconds"));
                            }
                            billed_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Outcome => {
                            if outcome__.is_some() {
                                return Err(serde::de::Error::duplicate_field("outcome"));
                            }
                            outcome__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EstimatedCost => {
                            if estimated_cost__.is_some() {
                                return Err(serde::de::Error::duplicate_field("estimatedCost"));
                            }
                            estimated_cost__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Currency => {
                            if currency__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currency"));
                            }
                            currency__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloudUsageRow {
                    job_id: job_id__.unwrap_or_default(),
                    attempt: attempt__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    pool: pool__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    provider_job_id: provider_job_id__.unwrap_or_default(),
                    vcpus_milli: vcpus_milli__.unwrap_or_default(),
                    memory_mib: memory_mib__.unwrap_or_default(),
                    gpus: gpus__.unwrap_or_default(),
                    disk_gib: disk_gib__.unwrap_or_default(),
                    arch: arch__.unwrap_or_default(),
                    submitted_at: submitted_at__,
                    started_at: started_at__,
                    finished_at: finished_at__,
                    billed_seconds: billed_seconds__.unwrap_or_default(),
                    outcome: outcome__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    estimated_cost: estimated_cost__.unwrap_or_default(),
                    currency: currency__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloudUsageRow", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloudUsageTotal {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.currency.is_empty() {
            len += 1;
        }
        if self.tasks != 0 {
            len += 1;
        }
        if self.billed_seconds != 0 {
            len += 1;
        }
        if self.estimated_cost != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloudUsageTotal", len)?;
        if !self.currency.is_empty() {
            struct_ser.serialize_field("currency", &self.currency)?;
        }
        if self.tasks != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("tasks", ToString::to_string(&self.tasks).as_str())?;
        }
        if self.billed_seconds != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("billed_seconds", ToString::to_string(&self.billed_seconds).as_str())?;
        }
        if self.estimated_cost != 0. {
            struct_ser.serialize_field("estimated_cost", &self.estimated_cost)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloudUsageTotal {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "currency",
            "tasks",
            "billed_seconds",
            "billedSeconds",
            "estimated_cost",
            "estimatedCost",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Currency,
            Tasks,
            BilledSeconds,
            EstimatedCost,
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
                            "currency" => Ok(GeneratedField::Currency),
                            "tasks" => Ok(GeneratedField::Tasks),
                            "billedSeconds" | "billed_seconds" => Ok(GeneratedField::BilledSeconds),
                            "estimatedCost" | "estimated_cost" => Ok(GeneratedField::EstimatedCost),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloudUsageTotal;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloudUsageTotal")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloudUsageTotal, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut currency__ = None;
                let mut tasks__ = None;
                let mut billed_seconds__ = None;
                let mut estimated_cost__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Currency => {
                            if currency__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currency"));
                            }
                            currency__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tasks => {
                            if tasks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tasks"));
                            }
                            tasks__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::BilledSeconds => {
                            if billed_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("billedSeconds"));
                            }
                            billed_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::EstimatedCost => {
                            if estimated_cost__.is_some() {
                                return Err(serde::de::Error::duplicate_field("estimatedCost"));
                            }
                            estimated_cost__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloudUsageTotal {
                    currency: currency__.unwrap_or_default(),
                    tasks: tasks__.unwrap_or_default(),
                    billed_seconds: billed_seconds__.unwrap_or_default(),
                    estimated_cost: estimated_cost__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloudUsageTotal", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for HoldVmRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.hold_id.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.HoldVmRequest", len)?;
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HoldVmRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "hold_id",
            "holdId",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            HoldId,
            Reason,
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
                            "holdId" | "hold_id" => Ok(GeneratedField::HoldId),
                            "reason" => Ok(GeneratedField::Reason),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = HoldVmRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.HoldVmRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HoldVmRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut hold_id__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(HoldVmRequest {
                    hold_id: hold_id__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.HoldVmRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobArtifactsReady {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.job_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.at.is_some() {
            len += 1;
        }
        if self.links.is_some() {
            len += 1;
        }
        if !self.commit.is_empty() {
            len += 1;
        }
        if !self.artifacts.is_empty() {
            len += 1;
        }
        if self.artifact_bytes != 0 {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobArtifactsReady", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.at.as_ref() {
            struct_ser.serialize_field("at", v)?;
        }
        if let Some(v) = self.links.as_ref() {
            struct_ser.serialize_field("links", v)?;
        }
        if !self.commit.is_empty() {
            struct_ser.serialize_field("commit", &self.commit)?;
        }
        if !self.artifacts.is_empty() {
            struct_ser.serialize_field("artifacts", &self.artifacts)?;
        }
        if self.artifact_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("artifact_bytes", ToString::to_string(&self.artifact_bytes).as_str())?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobArtifactsReady {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "job_id",
            "jobId",
            "owner",
            "labels",
            "state",
            "at",
            "links",
            "commit",
            "artifacts",
            "artifact_bytes",
            "artifactBytes",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            JobId,
            Owner,
            Labels,
            State,
            At,
            Links,
            Commit,
            Artifacts,
            ArtifactBytes,
            Metadata,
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
                            "meta" => Ok(GeneratedField::Meta),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "owner" => Ok(GeneratedField::Owner),
                            "labels" => Ok(GeneratedField::Labels),
                            "state" => Ok(GeneratedField::State),
                            "at" => Ok(GeneratedField::At),
                            "links" => Ok(GeneratedField::Links),
                            "commit" => Ok(GeneratedField::Commit),
                            "artifacts" => Ok(GeneratedField::Artifacts),
                            "artifactBytes" | "artifact_bytes" => Ok(GeneratedField::ArtifactBytes),
                            "metadata" => Ok(GeneratedField::Metadata),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobArtifactsReady;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobArtifactsReady")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobArtifactsReady, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut job_id__ = None;
                let mut owner__ = None;
                let mut labels__ = None;
                let mut state__ = None;
                let mut at__ = None;
                let mut links__ = None;
                let mut commit__ = None;
                let mut artifacts__ = None;
                let mut artifact_bytes__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::At => {
                            if at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("at"));
                            }
                            at__ = map_.next_value()?;
                        }
                        GeneratedField::Links => {
                            if links__.is_some() {
                                return Err(serde::de::Error::duplicate_field("links"));
                            }
                            links__ = map_.next_value()?;
                        }
                        GeneratedField::Commit => {
                            if commit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commit"));
                            }
                            commit__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Artifacts => {
                            if artifacts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("artifacts"));
                            }
                            artifacts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ArtifactBytes => {
                            if artifact_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("artifactBytes"));
                            }
                            artifact_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobArtifactsReady {
                    meta: meta__,
                    job_id: job_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    at: at__,
                    links: links__,
                    commit: commit__.unwrap_or_default(),
                    artifacts: artifacts__.unwrap_or_default(),
                    artifact_bytes: artifact_bytes__.unwrap_or_default(),
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobArtifactsReady", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobFinished {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.job_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.at.is_some() {
            len += 1;
        }
        if self.links.is_some() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if !self.error_detail.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if self.sink_receipt.is_some() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.cloud_pool.is_empty() {
            len += 1;
        }
        if self.bundle_receipt.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobFinished", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.at.as_ref() {
            struct_ser.serialize_field("at", v)?;
        }
        if let Some(v) = self.links.as_ref() {
            struct_ser.serialize_field("links", v)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if !self.error_detail.is_empty() {
            struct_ser.serialize_field("error_detail", &self.error_detail)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if let Some(v) = self.sink_receipt.as_ref() {
            struct_ser.serialize_field("sink_receipt", v)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.cloud_pool.is_empty() {
            struct_ser.serialize_field("cloud_pool", &self.cloud_pool)?;
        }
        if let Some(v) = self.bundle_receipt.as_ref() {
            struct_ser.serialize_field("bundle_receipt", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobFinished {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "job_id",
            "jobId",
            "owner",
            "labels",
            "state",
            "at",
            "links",
            "error",
            "error_detail",
            "errorDetail",
            "metadata",
            "sink_receipt",
            "sinkReceipt",
            "runtime",
            "cloud_pool",
            "cloudPool",
            "bundle_receipt",
            "bundleReceipt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            JobId,
            Owner,
            Labels,
            State,
            At,
            Links,
            Error,
            ErrorDetail,
            Metadata,
            SinkReceipt,
            Runtime,
            CloudPool,
            BundleReceipt,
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
                            "meta" => Ok(GeneratedField::Meta),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "owner" => Ok(GeneratedField::Owner),
                            "labels" => Ok(GeneratedField::Labels),
                            "state" => Ok(GeneratedField::State),
                            "at" => Ok(GeneratedField::At),
                            "links" => Ok(GeneratedField::Links),
                            "error" => Ok(GeneratedField::Error),
                            "errorDetail" | "error_detail" => Ok(GeneratedField::ErrorDetail),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "sinkReceipt" | "sink_receipt" => Ok(GeneratedField::SinkReceipt),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "cloudPool" | "cloud_pool" => Ok(GeneratedField::CloudPool),
                            "bundleReceipt" | "bundle_receipt" => Ok(GeneratedField::BundleReceipt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobFinished;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobFinished")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobFinished, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut job_id__ = None;
                let mut owner__ = None;
                let mut labels__ = None;
                let mut state__ = None;
                let mut at__ = None;
                let mut links__ = None;
                let mut error__ = None;
                let mut error_detail__ = None;
                let mut metadata__ = None;
                let mut sink_receipt__ = None;
                let mut runtime__ = None;
                let mut cloud_pool__ = None;
                let mut bundle_receipt__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::At => {
                            if at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("at"));
                            }
                            at__ = map_.next_value()?;
                        }
                        GeneratedField::Links => {
                            if links__.is_some() {
                                return Err(serde::de::Error::duplicate_field("links"));
                            }
                            links__ = map_.next_value()?;
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ErrorDetail => {
                            if error_detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("errorDetail"));
                            }
                            error_detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::SinkReceipt => {
                            if sink_receipt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sinkReceipt"));
                            }
                            sink_receipt__ = map_.next_value()?;
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CloudPool => {
                            if cloud_pool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cloudPool"));
                            }
                            cloud_pool__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BundleReceipt => {
                            if bundle_receipt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bundleReceipt"));
                            }
                            bundle_receipt__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobFinished {
                    meta: meta__,
                    job_id: job_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    at: at__,
                    links: links__,
                    error: error__.unwrap_or_default(),
                    error_detail: error_detail__.unwrap_or_default(),
                    metadata: metadata__,
                    sink_receipt: sink_receipt__,
                    runtime: runtime__.unwrap_or_default(),
                    cloud_pool: cloud_pool__.unwrap_or_default(),
                    bundle_receipt: bundle_receipt__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobFinished", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobLinks {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.api.is_empty() {
            len += 1;
        }
        if !self.web.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobLinks", len)?;
        if !self.api.is_empty() {
            struct_ser.serialize_field("api", &self.api)?;
        }
        if !self.web.is_empty() {
            struct_ser.serialize_field("web", &self.web)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobLinks {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "api",
            "web",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Api,
            Web,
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
                            "api" => Ok(GeneratedField::Api),
                            "web" => Ok(GeneratedField::Web),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobLinks;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobLinks")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobLinks, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut api__ = None;
                let mut web__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Api => {
                            if api__.is_some() {
                                return Err(serde::de::Error::duplicate_field("api"));
                            }
                            api__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Web => {
                            if web__.is_some() {
                                return Err(serde::de::Error::duplicate_field("web"));
                            }
                            web__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobLinks {
                    api: api__.unwrap_or_default(),
                    web: web__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobLinks", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobOutputSink {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.r#type.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.game_id.is_empty() {
            len += 1;
        }
        if !self.output_names.is_empty() {
            len += 1;
        }
        if !self.target.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobOutputSink", len)?;
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.game_id.is_empty() {
            struct_ser.serialize_field("game_id", &self.game_id)?;
        }
        if !self.output_names.is_empty() {
            struct_ser.serialize_field("output_names", &self.output_names)?;
        }
        if !self.target.is_empty() {
            struct_ser.serialize_field("target", &self.target)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobOutputSink {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "type",
            "project_id",
            "projectId",
            "game_id",
            "gameId",
            "output_names",
            "outputNames",
            "target",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
            ProjectId,
            GameId,
            OutputNames,
            Target,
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
                            "type" => Ok(GeneratedField::Type),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "gameId" | "game_id" => Ok(GeneratedField::GameId),
                            "outputNames" | "output_names" => Ok(GeneratedField::OutputNames),
                            "target" => Ok(GeneratedField::Target),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobOutputSink;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobOutputSink")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobOutputSink, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                let mut project_id__ = None;
                let mut game_id__ = None;
                let mut output_names__ = None;
                let mut target__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::GameId => {
                            if game_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gameId"));
                            }
                            game_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OutputNames => {
                            if output_names__.is_some() {
                                return Err(serde::de::Error::duplicate_field("outputNames"));
                            }
                            output_names__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Target => {
                            if target__.is_some() {
                                return Err(serde::de::Error::duplicate_field("target"));
                            }
                            target__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobOutputSink {
                    r#type: r#type__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    game_id: game_id__.unwrap_or_default(),
                    output_names: output_names__.unwrap_or_default(),
                    target: target__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobOutputSink", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobRemoteStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.pool.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.task_name.is_empty() {
            len += 1;
        }
        if !self.provider_job_id.is_empty() {
            len += 1;
        }
        if !self.log_cursor.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.status_reason.is_empty() {
            len += 1;
        }
        if self.queued_seconds != 0 {
            len += 1;
        }
        if self.running_seconds != 0 {
            len += 1;
        }
        if self.estimated_cost != 0. {
            len += 1;
        }
        if !self.currency.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobRemoteStatus", len)?;
        if !self.pool.is_empty() {
            struct_ser.serialize_field("pool", &self.pool)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.task_name.is_empty() {
            struct_ser.serialize_field("task_name", &self.task_name)?;
        }
        if !self.provider_job_id.is_empty() {
            struct_ser.serialize_field("provider_job_id", &self.provider_job_id)?;
        }
        if !self.log_cursor.is_empty() {
            struct_ser.serialize_field("log_cursor", &self.log_cursor)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.status_reason.is_empty() {
            struct_ser.serialize_field("status_reason", &self.status_reason)?;
        }
        if self.queued_seconds != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("queued_seconds", ToString::to_string(&self.queued_seconds).as_str())?;
        }
        if self.running_seconds != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("running_seconds", ToString::to_string(&self.running_seconds).as_str())?;
        }
        if self.estimated_cost != 0. {
            struct_ser.serialize_field("estimated_cost", &self.estimated_cost)?;
        }
        if !self.currency.is_empty() {
            struct_ser.serialize_field("currency", &self.currency)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobRemoteStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "pool",
            "provider",
            "task_name",
            "taskName",
            "provider_job_id",
            "providerJobId",
            "log_cursor",
            "logCursor",
            "state",
            "status_reason",
            "statusReason",
            "queued_seconds",
            "queuedSeconds",
            "running_seconds",
            "runningSeconds",
            "estimated_cost",
            "estimatedCost",
            "currency",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Pool,
            Provider,
            TaskName,
            ProviderJobId,
            LogCursor,
            State,
            StatusReason,
            QueuedSeconds,
            RunningSeconds,
            EstimatedCost,
            Currency,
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
                            "pool" => Ok(GeneratedField::Pool),
                            "provider" => Ok(GeneratedField::Provider),
                            "taskName" | "task_name" => Ok(GeneratedField::TaskName),
                            "providerJobId" | "provider_job_id" => Ok(GeneratedField::ProviderJobId),
                            "logCursor" | "log_cursor" => Ok(GeneratedField::LogCursor),
                            "state" => Ok(GeneratedField::State),
                            "statusReason" | "status_reason" => Ok(GeneratedField::StatusReason),
                            "queuedSeconds" | "queued_seconds" => Ok(GeneratedField::QueuedSeconds),
                            "runningSeconds" | "running_seconds" => Ok(GeneratedField::RunningSeconds),
                            "estimatedCost" | "estimated_cost" => Ok(GeneratedField::EstimatedCost),
                            "currency" => Ok(GeneratedField::Currency),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobRemoteStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobRemoteStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobRemoteStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut pool__ = None;
                let mut provider__ = None;
                let mut task_name__ = None;
                let mut provider_job_id__ = None;
                let mut log_cursor__ = None;
                let mut state__ = None;
                let mut status_reason__ = None;
                let mut queued_seconds__ = None;
                let mut running_seconds__ = None;
                let mut estimated_cost__ = None;
                let mut currency__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Pool => {
                            if pool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pool"));
                            }
                            pool__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TaskName => {
                            if task_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("taskName"));
                            }
                            task_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProviderJobId => {
                            if provider_job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("providerJobId"));
                            }
                            provider_job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LogCursor => {
                            if log_cursor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("logCursor"));
                            }
                            log_cursor__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StatusReason => {
                            if status_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("statusReason"));
                            }
                            status_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::QueuedSeconds => {
                            if queued_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("queuedSeconds"));
                            }
                            queued_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RunningSeconds => {
                            if running_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runningSeconds"));
                            }
                            running_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::EstimatedCost => {
                            if estimated_cost__.is_some() {
                                return Err(serde::de::Error::duplicate_field("estimatedCost"));
                            }
                            estimated_cost__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Currency => {
                            if currency__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currency"));
                            }
                            currency__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobRemoteStatus {
                    pool: pool__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    task_name: task_name__.unwrap_or_default(),
                    provider_job_id: provider_job_id__.unwrap_or_default(),
                    log_cursor: log_cursor__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    status_reason: status_reason__.unwrap_or_default(),
                    queued_seconds: queued_seconds__.unwrap_or_default(),
                    running_seconds: running_seconds__.unwrap_or_default(),
                    estimated_cost: estimated_cost__.unwrap_or_default(),
                    currency: currency__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobRemoteStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobStarted {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.job_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.at.is_some() {
            len += 1;
        }
        if self.links.is_some() {
            len += 1;
        }
        if self.attempt != 0 {
            len += 1;
        }
        if !self.lane.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.cloud_pool.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobStarted", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.at.as_ref() {
            struct_ser.serialize_field("at", v)?;
        }
        if let Some(v) = self.links.as_ref() {
            struct_ser.serialize_field("links", v)?;
        }
        if self.attempt != 0 {
            struct_ser.serialize_field("attempt", &self.attempt)?;
        }
        if !self.lane.is_empty() {
            struct_ser.serialize_field("lane", &self.lane)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.cloud_pool.is_empty() {
            struct_ser.serialize_field("cloud_pool", &self.cloud_pool)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobStarted {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "job_id",
            "jobId",
            "owner",
            "labels",
            "state",
            "at",
            "links",
            "attempt",
            "lane",
            "metadata",
            "runtime",
            "cloud_pool",
            "cloudPool",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            JobId,
            Owner,
            Labels,
            State,
            At,
            Links,
            Attempt,
            Lane,
            Metadata,
            Runtime,
            CloudPool,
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
                            "meta" => Ok(GeneratedField::Meta),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "owner" => Ok(GeneratedField::Owner),
                            "labels" => Ok(GeneratedField::Labels),
                            "state" => Ok(GeneratedField::State),
                            "at" => Ok(GeneratedField::At),
                            "links" => Ok(GeneratedField::Links),
                            "attempt" => Ok(GeneratedField::Attempt),
                            "lane" => Ok(GeneratedField::Lane),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "cloudPool" | "cloud_pool" => Ok(GeneratedField::CloudPool),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobStarted;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobStarted")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobStarted, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut job_id__ = None;
                let mut owner__ = None;
                let mut labels__ = None;
                let mut state__ = None;
                let mut at__ = None;
                let mut links__ = None;
                let mut attempt__ = None;
                let mut lane__ = None;
                let mut metadata__ = None;
                let mut runtime__ = None;
                let mut cloud_pool__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::At => {
                            if at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("at"));
                            }
                            at__ = map_.next_value()?;
                        }
                        GeneratedField::Links => {
                            if links__.is_some() {
                                return Err(serde::de::Error::duplicate_field("links"));
                            }
                            links__ = map_.next_value()?;
                        }
                        GeneratedField::Attempt => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attempt"));
                            }
                            attempt__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Lane => {
                            if lane__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lane"));
                            }
                            lane__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CloudPool => {
                            if cloud_pool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cloudPool"));
                            }
                            cloud_pool__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobStarted {
                    meta: meta__,
                    job_id: job_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    at: at__,
                    links: links__,
                    attempt: attempt__.unwrap_or_default(),
                    lane: lane__.unwrap_or_default(),
                    metadata: metadata__,
                    runtime: runtime__.unwrap_or_default(),
                    cloud_pool: cloud_pool__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobStarted", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobStepFinished {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.job_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.at.is_some() {
            len += 1;
        }
        if self.links.is_some() {
            len += 1;
        }
        if self.step_index != 0 {
            len += 1;
        }
        if !self.step.is_empty() {
            len += 1;
        }
        if !self.tool.is_empty() {
            len += 1;
        }
        if !self.outcome.is_empty() {
            len += 1;
        }
        if self.exit_code.is_some() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if !self.skip_when.is_empty() {
            len += 1;
        }
        if !self.pass_when.is_empty() {
            len += 1;
        }
        if self.output.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobStepFinished", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.at.as_ref() {
            struct_ser.serialize_field("at", v)?;
        }
        if let Some(v) = self.links.as_ref() {
            struct_ser.serialize_field("links", v)?;
        }
        if self.step_index != 0 {
            struct_ser.serialize_field("step_index", &self.step_index)?;
        }
        if !self.step.is_empty() {
            struct_ser.serialize_field("step", &self.step)?;
        }
        if !self.tool.is_empty() {
            struct_ser.serialize_field("tool", &self.tool)?;
        }
        if !self.outcome.is_empty() {
            struct_ser.serialize_field("outcome", &self.outcome)?;
        }
        if let Some(v) = self.exit_code.as_ref() {
            struct_ser.serialize_field("exit_code", v)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if !self.skip_when.is_empty() {
            struct_ser.serialize_field("skip_when", &self.skip_when)?;
        }
        if !self.pass_when.is_empty() {
            struct_ser.serialize_field("pass_when", &self.pass_when)?;
        }
        if let Some(v) = self.output.as_ref() {
            struct_ser.serialize_field("output", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobStepFinished {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "job_id",
            "jobId",
            "owner",
            "labels",
            "state",
            "at",
            "links",
            "step_index",
            "stepIndex",
            "step",
            "tool",
            "outcome",
            "exit_code",
            "exitCode",
            "error",
            "skip_when",
            "skipWhen",
            "pass_when",
            "passWhen",
            "output",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            JobId,
            Owner,
            Labels,
            State,
            At,
            Links,
            StepIndex,
            Step,
            Tool,
            Outcome,
            ExitCode,
            Error,
            SkipWhen,
            PassWhen,
            Output,
            Metadata,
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
                            "meta" => Ok(GeneratedField::Meta),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "owner" => Ok(GeneratedField::Owner),
                            "labels" => Ok(GeneratedField::Labels),
                            "state" => Ok(GeneratedField::State),
                            "at" => Ok(GeneratedField::At),
                            "links" => Ok(GeneratedField::Links),
                            "stepIndex" | "step_index" => Ok(GeneratedField::StepIndex),
                            "step" => Ok(GeneratedField::Step),
                            "tool" => Ok(GeneratedField::Tool),
                            "outcome" => Ok(GeneratedField::Outcome),
                            "exitCode" | "exit_code" => Ok(GeneratedField::ExitCode),
                            "error" => Ok(GeneratedField::Error),
                            "skipWhen" | "skip_when" => Ok(GeneratedField::SkipWhen),
                            "passWhen" | "pass_when" => Ok(GeneratedField::PassWhen),
                            "output" => Ok(GeneratedField::Output),
                            "metadata" => Ok(GeneratedField::Metadata),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobStepFinished;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobStepFinished")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobStepFinished, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut job_id__ = None;
                let mut owner__ = None;
                let mut labels__ = None;
                let mut state__ = None;
                let mut at__ = None;
                let mut links__ = None;
                let mut step_index__ = None;
                let mut step__ = None;
                let mut tool__ = None;
                let mut outcome__ = None;
                let mut exit_code__ = None;
                let mut error__ = None;
                let mut skip_when__ = None;
                let mut pass_when__ = None;
                let mut output__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::At => {
                            if at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("at"));
                            }
                            at__ = map_.next_value()?;
                        }
                        GeneratedField::Links => {
                            if links__.is_some() {
                                return Err(serde::de::Error::duplicate_field("links"));
                            }
                            links__ = map_.next_value()?;
                        }
                        GeneratedField::StepIndex => {
                            if step_index__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stepIndex"));
                            }
                            step_index__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Step => {
                            if step__.is_some() {
                                return Err(serde::de::Error::duplicate_field("step"));
                            }
                            step__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tool => {
                            if tool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tool"));
                            }
                            tool__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Outcome => {
                            if outcome__.is_some() {
                                return Err(serde::de::Error::duplicate_field("outcome"));
                            }
                            outcome__ = Some(map_.next_value()?);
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
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SkipWhen => {
                            if skip_when__.is_some() {
                                return Err(serde::de::Error::duplicate_field("skipWhen"));
                            }
                            skip_when__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PassWhen => {
                            if pass_when__.is_some() {
                                return Err(serde::de::Error::duplicate_field("passWhen"));
                            }
                            pass_when__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Output => {
                            if output__.is_some() {
                                return Err(serde::de::Error::duplicate_field("output"));
                            }
                            output__ = map_.next_value()?;
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobStepFinished {
                    meta: meta__,
                    job_id: job_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    at: at__,
                    links: links__,
                    step_index: step_index__.unwrap_or_default(),
                    step: step__.unwrap_or_default(),
                    tool: tool__.unwrap_or_default(),
                    outcome: outcome__.unwrap_or_default(),
                    exit_code: exit_code__,
                    error: error__.unwrap_or_default(),
                    skip_when: skip_when__.unwrap_or_default(),
                    pass_when: pass_when__.unwrap_or_default(),
                    output: output__,
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobStepFinished", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobSubmitted {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.job_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.at.is_some() {
            len += 1;
        }
        if self.links.is_some() {
            len += 1;
        }
        if self.priority != 0 {
            len += 1;
        }
        if !self.lane.is_empty() {
            len += 1;
        }
        if self.attempt != 0 {
            len += 1;
        }
        if !self.retry_of.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobSubmitted", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.at.as_ref() {
            struct_ser.serialize_field("at", v)?;
        }
        if let Some(v) = self.links.as_ref() {
            struct_ser.serialize_field("links", v)?;
        }
        if self.priority != 0 {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.lane.is_empty() {
            struct_ser.serialize_field("lane", &self.lane)?;
        }
        if self.attempt != 0 {
            struct_ser.serialize_field("attempt", &self.attempt)?;
        }
        if !self.retry_of.is_empty() {
            struct_ser.serialize_field("retry_of", &self.retry_of)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobSubmitted {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "job_id",
            "jobId",
            "owner",
            "labels",
            "state",
            "at",
            "links",
            "priority",
            "lane",
            "attempt",
            "retry_of",
            "retryOf",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            JobId,
            Owner,
            Labels,
            State,
            At,
            Links,
            Priority,
            Lane,
            Attempt,
            RetryOf,
            Metadata,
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
                            "meta" => Ok(GeneratedField::Meta),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "owner" => Ok(GeneratedField::Owner),
                            "labels" => Ok(GeneratedField::Labels),
                            "state" => Ok(GeneratedField::State),
                            "at" => Ok(GeneratedField::At),
                            "links" => Ok(GeneratedField::Links),
                            "priority" => Ok(GeneratedField::Priority),
                            "lane" => Ok(GeneratedField::Lane),
                            "attempt" => Ok(GeneratedField::Attempt),
                            "retryOf" | "retry_of" => Ok(GeneratedField::RetryOf),
                            "metadata" => Ok(GeneratedField::Metadata),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobSubmitted;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobSubmitted")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobSubmitted, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut job_id__ = None;
                let mut owner__ = None;
                let mut labels__ = None;
                let mut state__ = None;
                let mut at__ = None;
                let mut links__ = None;
                let mut priority__ = None;
                let mut lane__ = None;
                let mut attempt__ = None;
                let mut retry_of__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::At => {
                            if at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("at"));
                            }
                            at__ = map_.next_value()?;
                        }
                        GeneratedField::Links => {
                            if links__.is_some() {
                                return Err(serde::de::Error::duplicate_field("links"));
                            }
                            links__ = map_.next_value()?;
                        }
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Lane => {
                            if lane__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lane"));
                            }
                            lane__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Attempt => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attempt"));
                            }
                            attempt__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RetryOf => {
                            if retry_of__.is_some() {
                                return Err(serde::de::Error::duplicate_field("retryOf"));
                            }
                            retry_of__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobSubmitted {
                    meta: meta__,
                    job_id: job_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    at: at__,
                    links: links__,
                    priority: priority__.unwrap_or_default(),
                    lane: lane__.unwrap_or_default(),
                    attempt: attempt__.unwrap_or_default(),
                    retry_of: retry_of__.unwrap_or_default(),
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobSubmitted", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for LabelSelector {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.key.is_empty() {
            len += 1;
        }
        if !self.value.is_empty() {
            len += 1;
        }
        if self.has_value {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.LabelSelector", len)?;
        if !self.key.is_empty() {
            struct_ser.serialize_field("key", &self.key)?;
        }
        if !self.value.is_empty() {
            struct_ser.serialize_field("value", &self.value)?;
        }
        if self.has_value {
            struct_ser.serialize_field("has_value", &self.has_value)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for LabelSelector {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "key",
            "value",
            "has_value",
            "hasValue",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Key,
            Value,
            HasValue,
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
                            "key" => Ok(GeneratedField::Key),
                            "value" => Ok(GeneratedField::Value),
                            "hasValue" | "has_value" => Ok(GeneratedField::HasValue),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = LabelSelector;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.LabelSelector")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<LabelSelector, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut key__ = None;
                let mut value__ = None;
                let mut has_value__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Key => {
                            if key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("key"));
                            }
                            key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HasValue => {
                            if has_value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hasValue"));
                            }
                            has_value__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(LabelSelector {
                    key: key__.unwrap_or_default(),
                    value: value__.unwrap_or_default(),
                    has_value: has_value__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.LabelSelector", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListCloudPoolsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.pools.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListCloudPoolsResponse", len)?;
        if !self.pools.is_empty() {
            struct_ser.serialize_field("pools", &self.pools)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListCloudPoolsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "pools",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Pools,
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
                            "pools" => Ok(GeneratedField::Pools),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListCloudPoolsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListCloudPoolsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListCloudPoolsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut pools__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Pools => {
                            if pools__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pools"));
                            }
                            pools__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListCloudPoolsResponse {
                    pools: pools__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListCloudPoolsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for OutputSinkReceipt {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.r#type.is_empty() {
            len += 1;
        }
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.OutputSinkReceipt", len)?;
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for OutputSinkReceipt {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "type",
            "ref",
            "digest",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
            Ref,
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
                            "type" => Ok(GeneratedField::Type),
                            "ref" => Ok(GeneratedField::Ref),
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
            type Value = OutputSinkReceipt;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.OutputSinkReceipt")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<OutputSinkReceipt, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                let mut r#ref__ = None;
                let mut digest__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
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
                Ok(OutputSinkReceipt {
                    r#type: r#type__.unwrap_or_default(),
                    r#ref: r#ref__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.OutputSinkReceipt", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReleaseVmRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.generation != 0 {
            len += 1;
        }
        if self.force {
            len += 1;
        }
        if self.resume {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ReleaseVmRequest", len)?;
        if self.generation != 0 {
            struct_ser.serialize_field("generation", &self.generation)?;
        }
        if self.force {
            struct_ser.serialize_field("force", &self.force)?;
        }
        if self.resume {
            struct_ser.serialize_field("resume", &self.resume)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReleaseVmRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "generation",
            "force",
            "resume",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Generation,
            Force,
            Resume,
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
                            "generation" => Ok(GeneratedField::Generation),
                            "force" => Ok(GeneratedField::Force),
                            "resume" => Ok(GeneratedField::Resume),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReleaseVmRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ReleaseVmRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReleaseVmRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut generation__ = None;
                let mut force__ = None;
                let mut resume__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Force => {
                            if force__.is_some() {
                                return Err(serde::de::Error::duplicate_field("force"));
                            }
                            force__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Resume => {
                            if resume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resume"));
                            }
                            resume__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReleaseVmRequest {
                    generation: generation__.unwrap_or_default(),
                    force: force__.unwrap_or_default(),
                    resume: resume__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ReleaseVmRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmEvent {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.meta.is_some() {
            len += 1;
        }
        if !self.r#type.is_empty() {
            len += 1;
        }
        if !self.vm_id.is_empty() {
            len += 1;
        }
        if !self.vm_name.is_empty() {
            len += 1;
        }
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.runs_as.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.exit_code.is_some() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        if self.drain_deadline.is_some() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if self.hold.is_some() {
            len += 1;
        }
        if !self.release_outcome.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        if !self.vm_name.is_empty() {
            struct_ser.serialize_field("vm_name", &self.vm_name)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.runs_as.is_empty() {
            struct_ser.serialize_field("runs_as", &self.runs_as)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.exit_code.as_ref() {
            struct_ser.serialize_field("exit_code", v)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        if let Some(v) = self.drain_deadline.as_ref() {
            struct_ser.serialize_field("drain_deadline", v)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if let Some(v) = self.hold.as_ref() {
            struct_ser.serialize_field("hold", v)?;
        }
        if !self.release_outcome.is_empty() {
            struct_ser.serialize_field("release_outcome", &self.release_outcome)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "type",
            "vm_id",
            "vmId",
            "vm_name",
            "vmName",
            "node_id",
            "nodeId",
            "owner",
            "runs_as",
            "runsAs",
            "state",
            "exit_code",
            "exitCode",
            "reason",
            "timestamp",
            "drain_deadline",
            "drainDeadline",
            "tags",
            "labels",
            "metadata",
            "hold",
            "release_outcome",
            "releaseOutcome",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Type,
            VmId,
            VmName,
            NodeId,
            Owner,
            RunsAs,
            State,
            ExitCode,
            Reason,
            Timestamp,
            DrainDeadline,
            Tags,
            Labels,
            Metadata,
            Hold,
            ReleaseOutcome,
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
                            "meta" => Ok(GeneratedField::Meta),
                            "type" => Ok(GeneratedField::Type),
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            "vmName" | "vm_name" => Ok(GeneratedField::VmName),
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "owner" => Ok(GeneratedField::Owner),
                            "runsAs" | "runs_as" => Ok(GeneratedField::RunsAs),
                            "state" => Ok(GeneratedField::State),
                            "exitCode" | "exit_code" => Ok(GeneratedField::ExitCode),
                            "reason" => Ok(GeneratedField::Reason),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            "drainDeadline" | "drain_deadline" => Ok(GeneratedField::DrainDeadline),
                            "tags" => Ok(GeneratedField::Tags),
                            "labels" => Ok(GeneratedField::Labels),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "hold" => Ok(GeneratedField::Hold),
                            "releaseOutcome" | "release_outcome" => Ok(GeneratedField::ReleaseOutcome),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut r#type__ = None;
                let mut vm_id__ = None;
                let mut vm_name__ = None;
                let mut node_id__ = None;
                let mut owner__ = None;
                let mut runs_as__ = None;
                let mut state__ = None;
                let mut exit_code__ = None;
                let mut reason__ = None;
                let mut timestamp__ = None;
                let mut drain_deadline__ = None;
                let mut tags__ = None;
                let mut labels__ = None;
                let mut metadata__ = None;
                let mut hold__ = None;
                let mut release_outcome__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VmName => {
                            if vm_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmName"));
                            }
                            vm_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeId => {
                            if node_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeId"));
                            }
                            node_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RunsAs => {
                            if runs_as__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runsAs"));
                            }
                            runs_as__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExitCode => {
                            if exit_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exitCode"));
                            }
                            exit_code__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::DrainDeadline => {
                            if drain_deadline__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drainDeadline"));
                            }
                            drain_deadline__ = map_.next_value()?;
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::Hold => {
                            if hold__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hold"));
                            }
                            hold__ = map_.next_value()?;
                        }
                        GeneratedField::ReleaseOutcome => {
                            if release_outcome__.is_some() {
                                return Err(serde::de::Error::duplicate_field("releaseOutcome"));
                            }
                            release_outcome__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmEvent {
                    meta: meta__,
                    r#type: r#type__.unwrap_or_default(),
                    vm_id: vm_id__.unwrap_or_default(),
                    vm_name: vm_name__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    runs_as: runs_as__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    exit_code: exit_code__,
                    reason: reason__.unwrap_or_default(),
                    timestamp: timestamp__,
                    drain_deadline: drain_deadline__,
                    tags: tags__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    metadata: metadata__,
                    hold: hold__,
                    release_outcome: release_outcome__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmHold {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.held {
            len += 1;
        }
        if self.generation != 0 {
            len += 1;
        }
        if !self.hold_id.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if !self.principal.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmHold", len)?;
        if self.held {
            struct_ser.serialize_field("held", &self.held)?;
        }
        if self.generation != 0 {
            struct_ser.serialize_field("generation", &self.generation)?;
        }
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmHold {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "held",
            "generation",
            "hold_id",
            "holdId",
            "reason",
            "principal",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Held,
            Generation,
            HoldId,
            Reason,
            Principal,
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
                            "held" => Ok(GeneratedField::Held),
                            "generation" => Ok(GeneratedField::Generation),
                            "holdId" | "hold_id" => Ok(GeneratedField::HoldId),
                            "reason" => Ok(GeneratedField::Reason),
                            "principal" => Ok(GeneratedField::Principal),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmHold;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmHold")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmHold, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut held__ = None;
                let mut generation__ = None;
                let mut hold_id__ = None;
                let mut reason__ = None;
                let mut principal__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Held => {
                            if held__.is_some() {
                                return Err(serde::de::Error::duplicate_field("held"));
                            }
                            held__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmHold {
                    held: held__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    hold_id: hold_id__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmHold", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmRef {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.runs_as.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.image.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if self.draining {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.hold.is_some() {
            len += 1;
        }
        if self.paused {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmRef", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.runs_as.is_empty() {
            struct_ser.serialize_field("runs_as", &self.runs_as)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.image.is_empty() {
            struct_ser.serialize_field("image", &self.image)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if self.draining {
            struct_ser.serialize_field("draining", &self.draining)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.hold.as_ref() {
            struct_ser.serialize_field("hold", v)?;
        }
        if self.paused {
            struct_ser.serialize_field("paused", &self.paused)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "node_id",
            "nodeId",
            "owner",
            "runs_as",
            "runsAs",
            "state",
            "image",
            "runtime",
            "draining",
            "tags",
            "labels",
            "hold",
            "paused",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            NodeId,
            Owner,
            RunsAs,
            State,
            Image,
            Runtime,
            Draining,
            Tags,
            Labels,
            Hold,
            Paused,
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
                            "id" => Ok(GeneratedField::Id),
                            "name" => Ok(GeneratedField::Name),
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "owner" => Ok(GeneratedField::Owner),
                            "runsAs" | "runs_as" => Ok(GeneratedField::RunsAs),
                            "state" => Ok(GeneratedField::State),
                            "image" => Ok(GeneratedField::Image),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "draining" => Ok(GeneratedField::Draining),
                            "tags" => Ok(GeneratedField::Tags),
                            "labels" => Ok(GeneratedField::Labels),
                            "hold" => Ok(GeneratedField::Hold),
                            "paused" => Ok(GeneratedField::Paused),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut node_id__ = None;
                let mut owner__ = None;
                let mut runs_as__ = None;
                let mut state__ = None;
                let mut image__ = None;
                let mut runtime__ = None;
                let mut draining__ = None;
                let mut tags__ = None;
                let mut labels__ = None;
                let mut hold__ = None;
                let mut paused__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeId => {
                            if node_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeId"));
                            }
                            node_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RunsAs => {
                            if runs_as__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runsAs"));
                            }
                            runs_as__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Draining => {
                            if draining__.is_some() {
                                return Err(serde::de::Error::duplicate_field("draining"));
                            }
                            draining__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Hold => {
                            if hold__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hold"));
                            }
                            hold__ = map_.next_value()?;
                        }
                        GeneratedField::Paused => {
                            if paused__.is_some() {
                                return Err(serde::de::Error::duplicate_field("paused"));
                            }
                            paused__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmRef {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    runs_as: runs_as__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    image: image__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    draining: draining__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    hold: hold__,
                    paused: paused__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebhookDelivery {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.webhook_id.is_empty() {
            len += 1;
        }
        if !self.r#type.is_empty() {
            len += 1;
        }
        if self.attempted_at.is_some() {
            len += 1;
        }
        if self.status_code != 0 {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if self.next_retry_at.is_some() {
            len += 1;
        }
        if self.replay {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.WebhookDelivery", len)?;
        if !self.webhook_id.is_empty() {
            struct_ser.serialize_field("webhook_id", &self.webhook_id)?;
        }
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if let Some(v) = self.attempted_at.as_ref() {
            struct_ser.serialize_field("attempted_at", v)?;
        }
        if self.status_code != 0 {
            struct_ser.serialize_field("status_code", &self.status_code)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if let Some(v) = self.next_retry_at.as_ref() {
            struct_ser.serialize_field("next_retry_at", v)?;
        }
        if self.replay {
            struct_ser.serialize_field("replay", &self.replay)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebhookDelivery {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "webhook_id",
            "webhookId",
            "type",
            "attempted_at",
            "attemptedAt",
            "status_code",
            "statusCode",
            "error",
            "next_retry_at",
            "nextRetryAt",
            "replay",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            WebhookId,
            Type,
            AttemptedAt,
            StatusCode,
            Error,
            NextRetryAt,
            Replay,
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
                            "webhookId" | "webhook_id" => Ok(GeneratedField::WebhookId),
                            "type" => Ok(GeneratedField::Type),
                            "attemptedAt" | "attempted_at" => Ok(GeneratedField::AttemptedAt),
                            "statusCode" | "status_code" => Ok(GeneratedField::StatusCode),
                            "error" => Ok(GeneratedField::Error),
                            "nextRetryAt" | "next_retry_at" => Ok(GeneratedField::NextRetryAt),
                            "replay" => Ok(GeneratedField::Replay),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebhookDelivery;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.WebhookDelivery")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebhookDelivery, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut webhook_id__ = None;
                let mut r#type__ = None;
                let mut attempted_at__ = None;
                let mut status_code__ = None;
                let mut error__ = None;
                let mut next_retry_at__ = None;
                let mut replay__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::WebhookId => {
                            if webhook_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("webhookId"));
                            }
                            webhook_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AttemptedAt => {
                            if attempted_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attemptedAt"));
                            }
                            attempted_at__ = map_.next_value()?;
                        }
                        GeneratedField::StatusCode => {
                            if status_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("statusCode"));
                            }
                            status_code__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextRetryAt => {
                            if next_retry_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextRetryAt"));
                            }
                            next_retry_at__ = map_.next_value()?;
                        }
                        GeneratedField::Replay => {
                            if replay__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replay"));
                            }
                            replay__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebhookDelivery {
                    webhook_id: webhook_id__.unwrap_or_default(),
                    r#type: r#type__.unwrap_or_default(),
                    attempted_at: attempted_at__,
                    status_code: status_code__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    next_retry_at: next_retry_at__,
                    replay: replay__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.WebhookDelivery", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebhookSubscription {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.label_filter.is_empty() {
            len += 1;
        }
        if !self.events.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.disabled {
            len += 1;
        }
        if !self.disabled_reason.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.WebhookSubscription", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.label_filter.is_empty() {
            struct_ser.serialize_field("label_filter", &self.label_filter)?;
        }
        if !self.events.is_empty() {
            struct_ser.serialize_field("events", &self.events)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if self.disabled {
            struct_ser.serialize_field("disabled", &self.disabled)?;
        }
        if !self.disabled_reason.is_empty() {
            struct_ser.serialize_field("disabled_reason", &self.disabled_reason)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebhookSubscription {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "url",
            "label_filter",
            "labelFilter",
            "events",
            "created_at",
            "createdAt",
            "disabled",
            "disabled_reason",
            "disabledReason",
            "owner",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Url,
            LabelFilter,
            Events,
            CreatedAt,
            Disabled,
            DisabledReason,
            Owner,
            Metadata,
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
                            "id" => Ok(GeneratedField::Id),
                            "url" => Ok(GeneratedField::Url),
                            "labelFilter" | "label_filter" => Ok(GeneratedField::LabelFilter),
                            "events" => Ok(GeneratedField::Events),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "disabled" => Ok(GeneratedField::Disabled),
                            "disabledReason" | "disabled_reason" => Ok(GeneratedField::DisabledReason),
                            "owner" => Ok(GeneratedField::Owner),
                            "metadata" => Ok(GeneratedField::Metadata),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebhookSubscription;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.WebhookSubscription")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebhookSubscription, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut url__ = None;
                let mut label_filter__ = None;
                let mut events__ = None;
                let mut created_at__ = None;
                let mut disabled__ = None;
                let mut disabled_reason__ = None;
                let mut owner__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LabelFilter => {
                            if label_filter__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labelFilter"));
                            }
                            label_filter__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Events => {
                            if events__.is_some() {
                                return Err(serde::de::Error::duplicate_field("events"));
                            }
                            events__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::Disabled => {
                            if disabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("disabled"));
                            }
                            disabled__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisabledReason => {
                            if disabled_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("disabledReason"));
                            }
                            disabled_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebhookSubscription {
                    id: id__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    label_filter: label_filter__.unwrap_or_default(),
                    events: events__.unwrap_or_default(),
                    created_at: created_at__,
                    disabled: disabled__.unwrap_or_default(),
                    disabled_reason: disabled_reason__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.WebhookSubscription", FIELDS, GeneratedVisitor)
    }
}
