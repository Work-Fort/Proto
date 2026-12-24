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
impl serde::Serialize for AttachDriveRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.vm_id.is_empty() {
            len += 1;
        }
        if self.read_only {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.AttachDriveRequest", len)?;
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        if self.read_only {
            struct_ser.serialize_field("read_only", &self.read_only)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AttachDriveRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "vm_id",
            "vmId",
            "read_only",
            "readOnly",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            VmId,
            ReadOnly,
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
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            "readOnly" | "read_only" => Ok(GeneratedField::ReadOnly),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AttachDriveRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.AttachDriveRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AttachDriveRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut vm_id__ = None;
                let mut read_only__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReadOnly => {
                            if read_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readOnly"));
                            }
                            read_only__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AttachDriveRequest {
                    vm_id: vm_id__.unwrap_or_default(),
                    read_only: read_only__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.AttachDriveRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AttachHostDeviceRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.vm_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.AttachHostDeviceRequest", len)?;
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AttachHostDeviceRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "vm_id",
            "vmId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            VmId,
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
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AttachHostDeviceRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.AttachHostDeviceRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AttachHostDeviceRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut vm_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AttachHostDeviceRequest {
                    vm_id: vm_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.AttachHostDeviceRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloneDriveRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.source_volume_ref.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.mount_path.is_empty() {
            len += 1;
        }
        if !self.snapshot_name.is_empty() {
            len += 1;
        }
        if self.allow_live {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloneDriveRequest", len)?;
        if !self.source_volume_ref.is_empty() {
            struct_ser.serialize_field("source_volume_ref", &self.source_volume_ref)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.mount_path.is_empty() {
            struct_ser.serialize_field("mount_path", &self.mount_path)?;
        }
        if !self.snapshot_name.is_empty() {
            struct_ser.serialize_field("snapshot_name", &self.snapshot_name)?;
        }
        if self.allow_live {
            struct_ser.serialize_field("allow_live", &self.allow_live)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloneDriveRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "source_volume_ref",
            "sourceVolumeRef",
            "name",
            "mount_path",
            "mountPath",
            "snapshot_name",
            "snapshotName",
            "allow_live",
            "allowLive",
            "tags",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SourceVolumeRef,
            Name,
            MountPath,
            SnapshotName,
            AllowLive,
            Tags,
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
                            "sourceVolumeRef" | "source_volume_ref" => Ok(GeneratedField::SourceVolumeRef),
                            "name" => Ok(GeneratedField::Name),
                            "mountPath" | "mount_path" => Ok(GeneratedField::MountPath),
                            "snapshotName" | "snapshot_name" => Ok(GeneratedField::SnapshotName),
                            "allowLive" | "allow_live" => Ok(GeneratedField::AllowLive),
                            "tags" => Ok(GeneratedField::Tags),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloneDriveRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloneDriveRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloneDriveRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut source_volume_ref__ = None;
                let mut name__ = None;
                let mut mount_path__ = None;
                let mut snapshot_name__ = None;
                let mut allow_live__ = None;
                let mut tags__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SourceVolumeRef => {
                            if source_volume_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceVolumeRef"));
                            }
                            source_volume_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MountPath => {
                            if mount_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mountPath"));
                            }
                            mount_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SnapshotName => {
                            if snapshot_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotName"));
                            }
                            snapshot_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllowLive => {
                            if allow_live__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowLive"));
                            }
                            allow_live__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloneDriveRequest {
                    source_volume_ref: source_volume_ref__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    mount_path: mount_path__.unwrap_or_default(),
                    snapshot_name: snapshot_name__.unwrap_or_default(),
                    allow_live: allow_live__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloneDriveRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloneVmSnapshotRequest {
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
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CloneVmSnapshotRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloneVmSnapshotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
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
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloneVmSnapshotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CloneVmSnapshotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloneVmSnapshotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloneVmSnapshotRequest {
                    name: name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CloneVmSnapshotRequest", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for CreateDriveRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.size.is_empty() {
            len += 1;
        }
        if !self.mount_path.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CreateDriveRequest", len)?;
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.size.is_empty() {
            struct_ser.serialize_field("size", &self.size)?;
        }
        if !self.mount_path.is_empty() {
            struct_ser.serialize_field("mount_path", &self.mount_path)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateDriveRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "owner",
            "name",
            "size",
            "mount_path",
            "mountPath",
            "tags",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Owner,
            Name,
            Size,
            MountPath,
            Tags,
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
                            "owner" => Ok(GeneratedField::Owner),
                            "name" => Ok(GeneratedField::Name),
                            "size" => Ok(GeneratedField::Size),
                            "mountPath" | "mount_path" => Ok(GeneratedField::MountPath),
                            "tags" => Ok(GeneratedField::Tags),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateDriveRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CreateDriveRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateDriveRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut owner__ = None;
                let mut name__ = None;
                let mut size__ = None;
                let mut mount_path__ = None;
                let mut tags__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Size => {
                            if size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("size"));
                            }
                            size__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MountPath => {
                            if mount_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mountPath"));
                            }
                            mount_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateDriveRequest {
                    owner: owner__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    size: size__.unwrap_or_default(),
                    mount_path: mount_path__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CreateDriveRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateDriveSnapshotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.drive.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.expires_in.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CreateDriveSnapshotRequest", len)?;
        if !self.drive.is_empty() {
            struct_ser.serialize_field("drive", &self.drive)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.expires_in.is_empty() {
            struct_ser.serialize_field("expires_in", &self.expires_in)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateDriveSnapshotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "drive",
            "name",
            "expires_in",
            "expiresIn",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Drive,
            Name,
            ExpiresIn,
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
                            "drive" => Ok(GeneratedField::Drive),
                            "name" => Ok(GeneratedField::Name),
                            "expiresIn" | "expires_in" => Ok(GeneratedField::ExpiresIn),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateDriveSnapshotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CreateDriveSnapshotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateDriveSnapshotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut drive__ = None;
                let mut name__ = None;
                let mut expires_in__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Drive => {
                            if drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drive"));
                            }
                            drive__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresIn => {
                            if expires_in__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresIn"));
                            }
                            expires_in__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateDriveSnapshotRequest {
                    drive: drive__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    expires_in: expires_in__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CreateDriveSnapshotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateDriveSnapshotScheduleRequest {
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
        if !self.drive.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if self.all {
            len += 1;
        }
        if !self.interval.is_empty() {
            len += 1;
        }
        if !self.offset.is_empty() {
            len += 1;
        }
        if self.keep != 0 {
            len += 1;
        }
        if !self.max_age.is_empty() {
            len += 1;
        }
        if self.snapshot_space_bytes != 0 {
            len += 1;
        }
        if self.enabled.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CreateDriveSnapshotScheduleRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.drive.is_empty() {
            struct_ser.serialize_field("drive", &self.drive)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if self.all {
            struct_ser.serialize_field("all", &self.all)?;
        }
        if !self.interval.is_empty() {
            struct_ser.serialize_field("interval", &self.interval)?;
        }
        if !self.offset.is_empty() {
            struct_ser.serialize_field("offset", &self.offset)?;
        }
        if self.keep != 0 {
            struct_ser.serialize_field("keep", &self.keep)?;
        }
        if !self.max_age.is_empty() {
            struct_ser.serialize_field("max_age", &self.max_age)?;
        }
        if self.snapshot_space_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("snapshot_space_bytes", ToString::to_string(&self.snapshot_space_bytes).as_str())?;
        }
        if let Some(v) = self.enabled.as_ref() {
            struct_ser.serialize_field("enabled", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateDriveSnapshotScheduleRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "drive",
            "owner",
            "tags",
            "all",
            "interval",
            "offset",
            "keep",
            "max_age",
            "maxAge",
            "snapshot_space_bytes",
            "snapshotSpaceBytes",
            "enabled",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Drive,
            Owner,
            Tags,
            All,
            Interval,
            Offset,
            Keep,
            MaxAge,
            SnapshotSpaceBytes,
            Enabled,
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
                            "drive" => Ok(GeneratedField::Drive),
                            "owner" => Ok(GeneratedField::Owner),
                            "tags" => Ok(GeneratedField::Tags),
                            "all" => Ok(GeneratedField::All),
                            "interval" => Ok(GeneratedField::Interval),
                            "offset" => Ok(GeneratedField::Offset),
                            "keep" => Ok(GeneratedField::Keep),
                            "maxAge" | "max_age" => Ok(GeneratedField::MaxAge),
                            "snapshotSpaceBytes" | "snapshot_space_bytes" => Ok(GeneratedField::SnapshotSpaceBytes),
                            "enabled" => Ok(GeneratedField::Enabled),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateDriveSnapshotScheduleRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CreateDriveSnapshotScheduleRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateDriveSnapshotScheduleRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut drive__ = None;
                let mut owner__ = None;
                let mut tags__ = None;
                let mut all__ = None;
                let mut interval__ = None;
                let mut offset__ = None;
                let mut keep__ = None;
                let mut max_age__ = None;
                let mut snapshot_space_bytes__ = None;
                let mut enabled__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Drive => {
                            if drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drive"));
                            }
                            drive__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::All => {
                            if all__.is_some() {
                                return Err(serde::de::Error::duplicate_field("all"));
                            }
                            all__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Offset => {
                            if offset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("offset"));
                            }
                            offset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Keep => {
                            if keep__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keep"));
                            }
                            keep__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxAge => {
                            if max_age__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxAge"));
                            }
                            max_age__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SnapshotSpaceBytes => {
                            if snapshot_space_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotSpaceBytes"));
                            }
                            snapshot_space_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Enabled => {
                            if enabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enabled"));
                            }
                            enabled__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateDriveSnapshotScheduleRequest {
                    name: name__.unwrap_or_default(),
                    drive: drive__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    all: all__.unwrap_or_default(),
                    interval: interval__.unwrap_or_default(),
                    offset: offset__.unwrap_or_default(),
                    keep: keep__.unwrap_or_default(),
                    max_age: max_age__.unwrap_or_default(),
                    snapshot_space_bytes: snapshot_space_bytes__.unwrap_or_default(),
                    enabled: enabled__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CreateDriveSnapshotScheduleRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateHostDeviceRequest {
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
        if !self.host_path.is_empty() {
            len += 1;
        }
        if self.container_path.is_some() {
            len += 1;
        }
        if self.permissions.is_some() {
            len += 1;
        }
        if self.gid != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CreateHostDeviceRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.host_path.is_empty() {
            struct_ser.serialize_field("host_path", &self.host_path)?;
        }
        if let Some(v) = self.container_path.as_ref() {
            struct_ser.serialize_field("container_path", v)?;
        }
        if let Some(v) = self.permissions.as_ref() {
            struct_ser.serialize_field("permissions", v)?;
        }
        if self.gid != 0 {
            struct_ser.serialize_field("gid", &self.gid)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateHostDeviceRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "host_path",
            "hostPath",
            "container_path",
            "containerPath",
            "permissions",
            "gid",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            HostPath,
            ContainerPath,
            Permissions,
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
                            "name" => Ok(GeneratedField::Name),
                            "hostPath" | "host_path" => Ok(GeneratedField::HostPath),
                            "containerPath" | "container_path" => Ok(GeneratedField::ContainerPath),
                            "permissions" => Ok(GeneratedField::Permissions),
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
            type Value = CreateHostDeviceRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CreateHostDeviceRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateHostDeviceRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut host_path__ = None;
                let mut container_path__ = None;
                let mut permissions__ = None;
                let mut gid__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HostPath => {
                            if host_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hostPath"));
                            }
                            host_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContainerPath => {
                            if container_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("containerPath"));
                            }
                            container_path__ = map_.next_value()?;
                        }
                        GeneratedField::Permissions => {
                            if permissions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("permissions"));
                            }
                            permissions__ = map_.next_value()?;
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
                Ok(CreateHostDeviceRequest {
                    name: name__.unwrap_or_default(),
                    host_path: host_path__.unwrap_or_default(),
                    container_path: container_path__,
                    permissions: permissions__,
                    gid: gid__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CreateHostDeviceRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateProvisioningTemplateRequest {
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
        if !self.distro.is_empty() {
            len += 1;
        }
        if !self.script.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CreateProvisioningTemplateRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.distro.is_empty() {
            struct_ser.serialize_field("distro", &self.distro)?;
        }
        if !self.script.is_empty() {
            struct_ser.serialize_field("script", &self.script)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateProvisioningTemplateRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "distro",
            "script",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Distro,
            Script,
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
                            "distro" => Ok(GeneratedField::Distro),
                            "script" => Ok(GeneratedField::Script),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateProvisioningTemplateRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CreateProvisioningTemplateRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateProvisioningTemplateRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut distro__ = None;
                let mut script__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Distro => {
                            if distro__.is_some() {
                                return Err(serde::de::Error::duplicate_field("distro"));
                            }
                            distro__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Script => {
                            if script__.is_some() {
                                return Err(serde::de::Error::duplicate_field("script"));
                            }
                            script__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateProvisioningTemplateRequest {
                    name: name__.unwrap_or_default(),
                    distro: distro__.unwrap_or_default(),
                    script: script__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CreateProvisioningTemplateRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateVirtualNetworkRequest {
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
        if !self.cidr.is_empty() {
            len += 1;
        }
        if !self.bridge_name.is_empty() {
            len += 1;
        }
        if !self.isolation.is_empty() {
            len += 1;
        }
        if self.vpn_expose {
            len += 1;
        }
        if !self.firewall_rules.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CreateVirtualNetworkRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.cidr.is_empty() {
            struct_ser.serialize_field("cidr", &self.cidr)?;
        }
        if !self.bridge_name.is_empty() {
            struct_ser.serialize_field("bridge_name", &self.bridge_name)?;
        }
        if !self.isolation.is_empty() {
            struct_ser.serialize_field("isolation", &self.isolation)?;
        }
        if self.vpn_expose {
            struct_ser.serialize_field("vpn_expose", &self.vpn_expose)?;
        }
        if !self.firewall_rules.is_empty() {
            struct_ser.serialize_field("firewall_rules", &self.firewall_rules)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateVirtualNetworkRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "cidr",
            "bridge_name",
            "bridgeName",
            "isolation",
            "vpn_expose",
            "vpnExpose",
            "firewall_rules",
            "firewallRules",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Cidr,
            BridgeName,
            Isolation,
            VpnExpose,
            FirewallRules,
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
                            "cidr" => Ok(GeneratedField::Cidr),
                            "bridgeName" | "bridge_name" => Ok(GeneratedField::BridgeName),
                            "isolation" => Ok(GeneratedField::Isolation),
                            "vpnExpose" | "vpn_expose" => Ok(GeneratedField::VpnExpose),
                            "firewallRules" | "firewall_rules" => Ok(GeneratedField::FirewallRules),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateVirtualNetworkRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CreateVirtualNetworkRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateVirtualNetworkRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut cidr__ = None;
                let mut bridge_name__ = None;
                let mut isolation__ = None;
                let mut vpn_expose__ = None;
                let mut firewall_rules__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Cidr => {
                            if cidr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cidr"));
                            }
                            cidr__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BridgeName => {
                            if bridge_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bridgeName"));
                            }
                            bridge_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Isolation => {
                            if isolation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("isolation"));
                            }
                            isolation__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VpnExpose => {
                            if vpn_expose__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vpnExpose"));
                            }
                            vpn_expose__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FirewallRules => {
                            if firewall_rules__.is_some() {
                                return Err(serde::de::Error::duplicate_field("firewallRules"));
                            }
                            firewall_rules__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateVirtualNetworkRequest {
                    name: name__.unwrap_or_default(),
                    cidr: cidr__.unwrap_or_default(),
                    bridge_name: bridge_name__.unwrap_or_default(),
                    isolation: isolation__.unwrap_or_default(),
                    vpn_expose: vpn_expose__.unwrap_or_default(),
                    firewall_rules: firewall_rules__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CreateVirtualNetworkRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateVmRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if !self.user.is_empty() {
            len += 1;
        }
        if !self.additional_gids.is_empty() {
            len += 1;
        }
        if self.allow_root {
            len += 1;
        }
        if !self.allow_root_reason.is_empty() {
            len += 1;
        }
        if !self.image.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.network_id.is_empty() {
            len += 1;
        }
        if self.dns.is_some() {
            len += 1;
        }
        if !self.root_size.is_empty() {
            len += 1;
        }
        if self.cores != 0 {
            len += 1;
        }
        if self.memory_mib != 0 {
            len += 1;
        }
        if self.memory_gib != 0 {
            len += 1;
        }
        if self.idle_timeout_sec != 0 {
            len += 1;
        }
        if self.max_duration_sec != 0 {
            len += 1;
        }
        if self.stopped_ttl_sec != 0 {
            len += 1;
        }
        if self.stop_grace_sec != 0 {
            len += 1;
        }
        if !self.runs_as.is_empty() {
            len += 1;
        }
        if !self.restart_policy.is_empty() {
            len += 1;
        }
        if !self.restart_strategy.is_empty() {
            len += 1;
        }
        if self.restart_max_tries != 0 {
            len += 1;
        }
        if self.health_check.is_some() {
            len += 1;
        }
        if !self.shell.is_empty() {
            len += 1;
        }
        if self.init {
            len += 1;
        }
        if self.nested_containers {
            len += 1;
        }
        if !self.template.is_empty() {
            len += 1;
        }
        if !self.env.is_empty() {
            len += 1;
        }
        if !self.shares.is_empty() {
            len += 1;
        }
        if !self.principal.is_empty() {
            len += 1;
        }
        if !self.remote_devices.is_empty() {
            len += 1;
        }
        if !self.secret_files.is_empty() {
            len += 1;
        }
        if !self.secret_files_on_restart.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.endpoints.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CreateVmRequest", len)?;
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if !self.user.is_empty() {
            struct_ser.serialize_field("user", &self.user)?;
        }
        if !self.additional_gids.is_empty() {
            struct_ser.serialize_field("additional_gids", &self.additional_gids)?;
        }
        if self.allow_root {
            struct_ser.serialize_field("allow_root", &self.allow_root)?;
        }
        if !self.allow_root_reason.is_empty() {
            struct_ser.serialize_field("allow_root_reason", &self.allow_root_reason)?;
        }
        if !self.image.is_empty() {
            struct_ser.serialize_field("image", &self.image)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.network_id.is_empty() {
            struct_ser.serialize_field("network_id", &self.network_id)?;
        }
        if let Some(v) = self.dns.as_ref() {
            struct_ser.serialize_field("dns", v)?;
        }
        if !self.root_size.is_empty() {
            struct_ser.serialize_field("root_size", &self.root_size)?;
        }
        if self.cores != 0 {
            struct_ser.serialize_field("cores", &self.cores)?;
        }
        if self.memory_mib != 0 {
            struct_ser.serialize_field("memory_mib", &self.memory_mib)?;
        }
        if self.memory_gib != 0 {
            struct_ser.serialize_field("memory_gib", &self.memory_gib)?;
        }
        if self.idle_timeout_sec != 0 {
            struct_ser.serialize_field("idle_timeout_sec", &self.idle_timeout_sec)?;
        }
        if self.max_duration_sec != 0 {
            struct_ser.serialize_field("max_duration_sec", &self.max_duration_sec)?;
        }
        if self.stopped_ttl_sec != 0 {
            struct_ser.serialize_field("stopped_ttl_sec", &self.stopped_ttl_sec)?;
        }
        if self.stop_grace_sec != 0 {
            struct_ser.serialize_field("stop_grace_sec", &self.stop_grace_sec)?;
        }
        if !self.runs_as.is_empty() {
            struct_ser.serialize_field("runs_as", &self.runs_as)?;
        }
        if !self.restart_policy.is_empty() {
            struct_ser.serialize_field("restart_policy", &self.restart_policy)?;
        }
        if !self.restart_strategy.is_empty() {
            struct_ser.serialize_field("restart_strategy", &self.restart_strategy)?;
        }
        if self.restart_max_tries != 0 {
            struct_ser.serialize_field("restart_max_tries", &self.restart_max_tries)?;
        }
        if let Some(v) = self.health_check.as_ref() {
            struct_ser.serialize_field("health_check", v)?;
        }
        if !self.shell.is_empty() {
            struct_ser.serialize_field("shell", &self.shell)?;
        }
        if self.init {
            struct_ser.serialize_field("init", &self.init)?;
        }
        if self.nested_containers {
            struct_ser.serialize_field("nested_containers", &self.nested_containers)?;
        }
        if !self.template.is_empty() {
            struct_ser.serialize_field("template", &self.template)?;
        }
        if !self.env.is_empty() {
            struct_ser.serialize_field("env", &self.env)?;
        }
        if !self.shares.is_empty() {
            struct_ser.serialize_field("shares", &self.shares)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if !self.remote_devices.is_empty() {
            struct_ser.serialize_field("remote_devices", &self.remote_devices)?;
        }
        if !self.secret_files.is_empty() {
            struct_ser.serialize_field("secret_files", &self.secret_files)?;
        }
        if !self.secret_files_on_restart.is_empty() {
            struct_ser.serialize_field("secret_files_on_restart", &self.secret_files_on_restart)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.endpoints.is_empty() {
            struct_ser.serialize_field("endpoints", &self.endpoints)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateVmRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "owner",
            "name",
            "tags",
            "labels",
            "user",
            "additional_gids",
            "additionalGids",
            "allow_root",
            "allowRoot",
            "allow_root_reason",
            "allowRootReason",
            "image",
            "runtime",
            "network_id",
            "networkId",
            "dns",
            "root_size",
            "rootSize",
            "cores",
            "memory_mib",
            "memoryMib",
            "memory_gib",
            "memoryGib",
            "idle_timeout_sec",
            "idleTimeoutSec",
            "max_duration_sec",
            "maxDurationSec",
            "stopped_ttl_sec",
            "stoppedTtlSec",
            "stop_grace_sec",
            "stopGraceSec",
            "runs_as",
            "runsAs",
            "restart_policy",
            "restartPolicy",
            "restart_strategy",
            "restartStrategy",
            "restart_max_tries",
            "restartMaxTries",
            "health_check",
            "healthCheck",
            "shell",
            "init",
            "nested_containers",
            "nestedContainers",
            "template",
            "env",
            "shares",
            "principal",
            "remote_devices",
            "remoteDevices",
            "secret_files",
            "secretFiles",
            "secret_files_on_restart",
            "secretFilesOnRestart",
            "project_id",
            "projectId",
            "endpoints",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Owner,
            Name,
            Tags,
            Labels,
            User,
            AdditionalGids,
            AllowRoot,
            AllowRootReason,
            Image,
            Runtime,
            NetworkId,
            Dns,
            RootSize,
            Cores,
            MemoryMib,
            MemoryGib,
            IdleTimeoutSec,
            MaxDurationSec,
            StoppedTtlSec,
            StopGraceSec,
            RunsAs,
            RestartPolicy,
            RestartStrategy,
            RestartMaxTries,
            HealthCheck,
            Shell,
            Init,
            NestedContainers,
            Template,
            Env,
            Shares,
            Principal,
            RemoteDevices,
            SecretFiles,
            SecretFilesOnRestart,
            ProjectId,
            Endpoints,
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
                            "owner" => Ok(GeneratedField::Owner),
                            "name" => Ok(GeneratedField::Name),
                            "tags" => Ok(GeneratedField::Tags),
                            "labels" => Ok(GeneratedField::Labels),
                            "user" => Ok(GeneratedField::User),
                            "additionalGids" | "additional_gids" => Ok(GeneratedField::AdditionalGids),
                            "allowRoot" | "allow_root" => Ok(GeneratedField::AllowRoot),
                            "allowRootReason" | "allow_root_reason" => Ok(GeneratedField::AllowRootReason),
                            "image" => Ok(GeneratedField::Image),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "networkId" | "network_id" => Ok(GeneratedField::NetworkId),
                            "dns" => Ok(GeneratedField::Dns),
                            "rootSize" | "root_size" => Ok(GeneratedField::RootSize),
                            "cores" => Ok(GeneratedField::Cores),
                            "memoryMib" | "memory_mib" => Ok(GeneratedField::MemoryMib),
                            "memoryGib" | "memory_gib" => Ok(GeneratedField::MemoryGib),
                            "idleTimeoutSec" | "idle_timeout_sec" => Ok(GeneratedField::IdleTimeoutSec),
                            "maxDurationSec" | "max_duration_sec" => Ok(GeneratedField::MaxDurationSec),
                            "stoppedTtlSec" | "stopped_ttl_sec" => Ok(GeneratedField::StoppedTtlSec),
                            "stopGraceSec" | "stop_grace_sec" => Ok(GeneratedField::StopGraceSec),
                            "runsAs" | "runs_as" => Ok(GeneratedField::RunsAs),
                            "restartPolicy" | "restart_policy" => Ok(GeneratedField::RestartPolicy),
                            "restartStrategy" | "restart_strategy" => Ok(GeneratedField::RestartStrategy),
                            "restartMaxTries" | "restart_max_tries" => Ok(GeneratedField::RestartMaxTries),
                            "healthCheck" | "health_check" => Ok(GeneratedField::HealthCheck),
                            "shell" => Ok(GeneratedField::Shell),
                            "init" => Ok(GeneratedField::Init),
                            "nestedContainers" | "nested_containers" => Ok(GeneratedField::NestedContainers),
                            "template" => Ok(GeneratedField::Template),
                            "env" => Ok(GeneratedField::Env),
                            "shares" => Ok(GeneratedField::Shares),
                            "principal" => Ok(GeneratedField::Principal),
                            "remoteDevices" | "remote_devices" => Ok(GeneratedField::RemoteDevices),
                            "secretFiles" | "secret_files" => Ok(GeneratedField::SecretFiles),
                            "secretFilesOnRestart" | "secret_files_on_restart" => Ok(GeneratedField::SecretFilesOnRestart),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "endpoints" => Ok(GeneratedField::Endpoints),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateVmRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CreateVmRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateVmRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut owner__ = None;
                let mut name__ = None;
                let mut tags__ = None;
                let mut labels__ = None;
                let mut user__ = None;
                let mut additional_gids__ = None;
                let mut allow_root__ = None;
                let mut allow_root_reason__ = None;
                let mut image__ = None;
                let mut runtime__ = None;
                let mut network_id__ = None;
                let mut dns__ = None;
                let mut root_size__ = None;
                let mut cores__ = None;
                let mut memory_mib__ = None;
                let mut memory_gib__ = None;
                let mut idle_timeout_sec__ = None;
                let mut max_duration_sec__ = None;
                let mut stopped_ttl_sec__ = None;
                let mut stop_grace_sec__ = None;
                let mut runs_as__ = None;
                let mut restart_policy__ = None;
                let mut restart_strategy__ = None;
                let mut restart_max_tries__ = None;
                let mut health_check__ = None;
                let mut shell__ = None;
                let mut init__ = None;
                let mut nested_containers__ = None;
                let mut template__ = None;
                let mut env__ = None;
                let mut shares__ = None;
                let mut principal__ = None;
                let mut remote_devices__ = None;
                let mut secret_files__ = None;
                let mut secret_files_on_restart__ = None;
                let mut project_id__ = None;
                let mut endpoints__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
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
                        GeneratedField::User => {
                            if user__.is_some() {
                                return Err(serde::de::Error::duplicate_field("user"));
                            }
                            user__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AdditionalGids => {
                            if additional_gids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("additionalGids"));
                            }
                            additional_gids__ = 
                                Some(map_.next_value::<Vec<::pbjson::private::NumberDeserialize<_>>>()?
                                    .into_iter().map(|x| x.0).collect())
                            ;
                        }
                        GeneratedField::AllowRoot => {
                            if allow_root__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowRoot"));
                            }
                            allow_root__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllowRootReason => {
                            if allow_root_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowRootReason"));
                            }
                            allow_root_reason__ = Some(map_.next_value()?);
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
                        GeneratedField::NetworkId => {
                            if network_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("networkId"));
                            }
                            network_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Dns => {
                            if dns__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dns"));
                            }
                            dns__ = map_.next_value()?;
                        }
                        GeneratedField::RootSize => {
                            if root_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rootSize"));
                            }
                            root_size__ = Some(map_.next_value()?);
                        }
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
                        GeneratedField::MemoryGib => {
                            if memory_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memoryGib"));
                            }
                            memory_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::IdleTimeoutSec => {
                            if idle_timeout_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idleTimeoutSec"));
                            }
                            idle_timeout_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxDurationSec => {
                            if max_duration_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxDurationSec"));
                            }
                            max_duration_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::StoppedTtlSec => {
                            if stopped_ttl_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stoppedTtlSec"));
                            }
                            stopped_ttl_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::StopGraceSec => {
                            if stop_grace_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stopGraceSec"));
                            }
                            stop_grace_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RunsAs => {
                            if runs_as__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runsAs"));
                            }
                            runs_as__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RestartPolicy => {
                            if restart_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartPolicy"));
                            }
                            restart_policy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RestartStrategy => {
                            if restart_strategy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartStrategy"));
                            }
                            restart_strategy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RestartMaxTries => {
                            if restart_max_tries__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartMaxTries"));
                            }
                            restart_max_tries__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::HealthCheck => {
                            if health_check__.is_some() {
                                return Err(serde::de::Error::duplicate_field("healthCheck"));
                            }
                            health_check__ = map_.next_value()?;
                        }
                        GeneratedField::Shell => {
                            if shell__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shell"));
                            }
                            shell__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Init => {
                            if init__.is_some() {
                                return Err(serde::de::Error::duplicate_field("init"));
                            }
                            init__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NestedContainers => {
                            if nested_containers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nestedContainers"));
                            }
                            nested_containers__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Template => {
                            if template__.is_some() {
                                return Err(serde::de::Error::duplicate_field("template"));
                            }
                            template__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Env => {
                            if env__.is_some() {
                                return Err(serde::de::Error::duplicate_field("env"));
                            }
                            env__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Shares => {
                            if shares__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shares"));
                            }
                            shares__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RemoteDevices => {
                            if remote_devices__.is_some() {
                                return Err(serde::de::Error::duplicate_field("remoteDevices"));
                            }
                            remote_devices__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretFiles => {
                            if secret_files__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretFiles"));
                            }
                            secret_files__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretFilesOnRestart => {
                            if secret_files_on_restart__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretFilesOnRestart"));
                            }
                            secret_files_on_restart__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Endpoints => {
                            if endpoints__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endpoints"));
                            }
                            endpoints__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateVmRequest {
                    owner: owner__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    user: user__.unwrap_or_default(),
                    additional_gids: additional_gids__.unwrap_or_default(),
                    allow_root: allow_root__.unwrap_or_default(),
                    allow_root_reason: allow_root_reason__.unwrap_or_default(),
                    image: image__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    network_id: network_id__.unwrap_or_default(),
                    dns: dns__,
                    root_size: root_size__.unwrap_or_default(),
                    cores: cores__.unwrap_or_default(),
                    memory_mib: memory_mib__.unwrap_or_default(),
                    memory_gib: memory_gib__.unwrap_or_default(),
                    idle_timeout_sec: idle_timeout_sec__.unwrap_or_default(),
                    max_duration_sec: max_duration_sec__.unwrap_or_default(),
                    stopped_ttl_sec: stopped_ttl_sec__.unwrap_or_default(),
                    stop_grace_sec: stop_grace_sec__.unwrap_or_default(),
                    runs_as: runs_as__.unwrap_or_default(),
                    restart_policy: restart_policy__.unwrap_or_default(),
                    restart_strategy: restart_strategy__.unwrap_or_default(),
                    restart_max_tries: restart_max_tries__.unwrap_or_default(),
                    health_check: health_check__,
                    shell: shell__.unwrap_or_default(),
                    init: init__.unwrap_or_default(),
                    nested_containers: nested_containers__.unwrap_or_default(),
                    template: template__.unwrap_or_default(),
                    env: env__.unwrap_or_default(),
                    shares: shares__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    remote_devices: remote_devices__.unwrap_or_default(),
                    secret_files: secret_files__.unwrap_or_default(),
                    secret_files_on_restart: secret_files_on_restart__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    endpoints: endpoints__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CreateVmRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateVmSnapshotRequest {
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
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.CreateVmSnapshotRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateVmSnapshotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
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
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateVmSnapshotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.CreateVmSnapshotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateVmSnapshotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateVmSnapshotRequest {
                    name: name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.CreateVmSnapshotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Drive {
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
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if self.size_bytes != 0 {
            len += 1;
        }
        if !self.mount_path.is_empty() {
            len += 1;
        }
        if !self.vm_id.is_empty() {
            len += 1;
        }
        if self.read_only {
            len += 1;
        }
        if !self.attachments.is_empty() {
            len += 1;
        }
        if !self.created_at.is_empty() {
            len += 1;
        }
        if !self.tier.is_empty() {
            len += 1;
        }
        if self.pin_hot {
            len += 1;
        }
        if !self.tier_updated_at.is_empty() {
            len += 1;
        }
        if self.snapshot_count != 0 {
            len += 1;
        }
        if self.snapshot_space_bytes != 0 {
            len += 1;
        }
        if self.snapshot_space_full {
            len += 1;
        }
        if !self.source_volume_ref.is_empty() {
            len += 1;
        }
        if !self.snapshot_name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.Drive", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.size_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size_bytes", ToString::to_string(&self.size_bytes).as_str())?;
        }
        if !self.mount_path.is_empty() {
            struct_ser.serialize_field("mount_path", &self.mount_path)?;
        }
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        if self.read_only {
            struct_ser.serialize_field("read_only", &self.read_only)?;
        }
        if !self.attachments.is_empty() {
            struct_ser.serialize_field("attachments", &self.attachments)?;
        }
        if !self.created_at.is_empty() {
            struct_ser.serialize_field("created_at", &self.created_at)?;
        }
        if !self.tier.is_empty() {
            struct_ser.serialize_field("tier", &self.tier)?;
        }
        if self.pin_hot {
            struct_ser.serialize_field("pin_hot", &self.pin_hot)?;
        }
        if !self.tier_updated_at.is_empty() {
            struct_ser.serialize_field("tier_updated_at", &self.tier_updated_at)?;
        }
        if self.snapshot_count != 0 {
            struct_ser.serialize_field("snapshot_count", &self.snapshot_count)?;
        }
        if self.snapshot_space_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("snapshot_space_bytes", ToString::to_string(&self.snapshot_space_bytes).as_str())?;
        }
        if self.snapshot_space_full {
            struct_ser.serialize_field("snapshot_space_full", &self.snapshot_space_full)?;
        }
        if !self.source_volume_ref.is_empty() {
            struct_ser.serialize_field("source_volume_ref", &self.source_volume_ref)?;
        }
        if !self.snapshot_name.is_empty() {
            struct_ser.serialize_field("snapshot_name", &self.snapshot_name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Drive {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "node_id",
            "nodeId",
            "owner",
            "tags",
            "name",
            "size_bytes",
            "sizeBytes",
            "mount_path",
            "mountPath",
            "vm_id",
            "vmId",
            "read_only",
            "readOnly",
            "attachments",
            "created_at",
            "createdAt",
            "tier",
            "pin_hot",
            "pinHot",
            "tier_updated_at",
            "tierUpdatedAt",
            "snapshot_count",
            "snapshotCount",
            "snapshot_space_bytes",
            "snapshotSpaceBytes",
            "snapshot_space_full",
            "snapshotSpaceFull",
            "source_volume_ref",
            "sourceVolumeRef",
            "snapshot_name",
            "snapshotName",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            NodeId,
            Owner,
            Tags,
            Name,
            SizeBytes,
            MountPath,
            VmId,
            ReadOnly,
            Attachments,
            CreatedAt,
            Tier,
            PinHot,
            TierUpdatedAt,
            SnapshotCount,
            SnapshotSpaceBytes,
            SnapshotSpaceFull,
            SourceVolumeRef,
            SnapshotName,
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
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "owner" => Ok(GeneratedField::Owner),
                            "tags" => Ok(GeneratedField::Tags),
                            "name" => Ok(GeneratedField::Name),
                            "sizeBytes" | "size_bytes" => Ok(GeneratedField::SizeBytes),
                            "mountPath" | "mount_path" => Ok(GeneratedField::MountPath),
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            "readOnly" | "read_only" => Ok(GeneratedField::ReadOnly),
                            "attachments" => Ok(GeneratedField::Attachments),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "tier" => Ok(GeneratedField::Tier),
                            "pinHot" | "pin_hot" => Ok(GeneratedField::PinHot),
                            "tierUpdatedAt" | "tier_updated_at" => Ok(GeneratedField::TierUpdatedAt),
                            "snapshotCount" | "snapshot_count" => Ok(GeneratedField::SnapshotCount),
                            "snapshotSpaceBytes" | "snapshot_space_bytes" => Ok(GeneratedField::SnapshotSpaceBytes),
                            "snapshotSpaceFull" | "snapshot_space_full" => Ok(GeneratedField::SnapshotSpaceFull),
                            "sourceVolumeRef" | "source_volume_ref" => Ok(GeneratedField::SourceVolumeRef),
                            "snapshotName" | "snapshot_name" => Ok(GeneratedField::SnapshotName),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Drive;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.Drive")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Drive, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut node_id__ = None;
                let mut owner__ = None;
                let mut tags__ = None;
                let mut name__ = None;
                let mut size_bytes__ = None;
                let mut mount_path__ = None;
                let mut vm_id__ = None;
                let mut read_only__ = None;
                let mut attachments__ = None;
                let mut created_at__ = None;
                let mut tier__ = None;
                let mut pin_hot__ = None;
                let mut tier_updated_at__ = None;
                let mut snapshot_count__ = None;
                let mut snapshot_space_bytes__ = None;
                let mut snapshot_space_full__ = None;
                let mut source_volume_ref__ = None;
                let mut snapshot_name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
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
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SizeBytes => {
                            if size_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sizeBytes"));
                            }
                            size_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MountPath => {
                            if mount_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mountPath"));
                            }
                            mount_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReadOnly => {
                            if read_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readOnly"));
                            }
                            read_only__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Attachments => {
                            if attachments__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attachments"));
                            }
                            attachments__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tier => {
                            if tier__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tier"));
                            }
                            tier__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PinHot => {
                            if pin_hot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pinHot"));
                            }
                            pin_hot__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TierUpdatedAt => {
                            if tier_updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tierUpdatedAt"));
                            }
                            tier_updated_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SnapshotCount => {
                            if snapshot_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotCount"));
                            }
                            snapshot_count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SnapshotSpaceBytes => {
                            if snapshot_space_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotSpaceBytes"));
                            }
                            snapshot_space_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SnapshotSpaceFull => {
                            if snapshot_space_full__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotSpaceFull"));
                            }
                            snapshot_space_full__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourceVolumeRef => {
                            if source_volume_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceVolumeRef"));
                            }
                            source_volume_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SnapshotName => {
                            if snapshot_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotName"));
                            }
                            snapshot_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Drive {
                    id: id__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    size_bytes: size_bytes__.unwrap_or_default(),
                    mount_path: mount_path__.unwrap_or_default(),
                    vm_id: vm_id__.unwrap_or_default(),
                    read_only: read_only__.unwrap_or_default(),
                    attachments: attachments__.unwrap_or_default(),
                    created_at: created_at__.unwrap_or_default(),
                    tier: tier__.unwrap_or_default(),
                    pin_hot: pin_hot__.unwrap_or_default(),
                    tier_updated_at: tier_updated_at__.unwrap_or_default(),
                    snapshot_count: snapshot_count__.unwrap_or_default(),
                    snapshot_space_bytes: snapshot_space_bytes__.unwrap_or_default(),
                    snapshot_space_full: snapshot_space_full__.unwrap_or_default(),
                    source_volume_ref: source_volume_ref__.unwrap_or_default(),
                    snapshot_name: snapshot_name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.Drive", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DriveAttachment {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.vm_id.is_empty() {
            len += 1;
        }
        if self.read_only {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.DriveAttachment", len)?;
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        if self.read_only {
            struct_ser.serialize_field("read_only", &self.read_only)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DriveAttachment {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "vm_id",
            "vmId",
            "read_only",
            "readOnly",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            VmId,
            ReadOnly,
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
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            "readOnly" | "read_only" => Ok(GeneratedField::ReadOnly),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DriveAttachment;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.DriveAttachment")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DriveAttachment, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut vm_id__ = None;
                let mut read_only__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReadOnly => {
                            if read_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readOnly"));
                            }
                            read_only__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DriveAttachment {
                    vm_id: vm_id__.unwrap_or_default(),
                    read_only: read_only__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.DriveAttachment", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DriveSnapshot {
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
        if !self.drive_id.is_empty() {
            len += 1;
        }
        if !self.drive_name.is_empty() {
            len += 1;
        }
        if self.drive_deleted {
            len += 1;
        }
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if self.size_bytes != 0 {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.schedule_id.is_empty() {
            len += 1;
        }
        if !self.created_at.is_empty() {
            len += 1;
        }
        if !self.created_by.is_empty() {
            len += 1;
        }
        if !self.expires_at.is_empty() {
            len += 1;
        }
        if self.exclusive_bytes != 0 {
            len += 1;
        }
        if !self.deleted_at.is_empty() {
            len += 1;
        }
        if !self.deleted_by.is_empty() {
            len += 1;
        }
        if !self.delete_reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.DriveSnapshot", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.drive_id.is_empty() {
            struct_ser.serialize_field("drive_id", &self.drive_id)?;
        }
        if !self.drive_name.is_empty() {
            struct_ser.serialize_field("drive_name", &self.drive_name)?;
        }
        if self.drive_deleted {
            struct_ser.serialize_field("drive_deleted", &self.drive_deleted)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if self.size_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size_bytes", ToString::to_string(&self.size_bytes).as_str())?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.schedule_id.is_empty() {
            struct_ser.serialize_field("schedule_id", &self.schedule_id)?;
        }
        if !self.created_at.is_empty() {
            struct_ser.serialize_field("created_at", &self.created_at)?;
        }
        if !self.created_by.is_empty() {
            struct_ser.serialize_field("created_by", &self.created_by)?;
        }
        if !self.expires_at.is_empty() {
            struct_ser.serialize_field("expires_at", &self.expires_at)?;
        }
        if self.exclusive_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("exclusive_bytes", ToString::to_string(&self.exclusive_bytes).as_str())?;
        }
        if !self.deleted_at.is_empty() {
            struct_ser.serialize_field("deleted_at", &self.deleted_at)?;
        }
        if !self.deleted_by.is_empty() {
            struct_ser.serialize_field("deleted_by", &self.deleted_by)?;
        }
        if !self.delete_reason.is_empty() {
            struct_ser.serialize_field("delete_reason", &self.delete_reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DriveSnapshot {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "drive_id",
            "driveId",
            "drive_name",
            "driveName",
            "drive_deleted",
            "driveDeleted",
            "node_id",
            "nodeId",
            "owner",
            "tags",
            "size_bytes",
            "sizeBytes",
            "name",
            "kind",
            "schedule_id",
            "scheduleId",
            "created_at",
            "createdAt",
            "created_by",
            "createdBy",
            "expires_at",
            "expiresAt",
            "exclusive_bytes",
            "exclusiveBytes",
            "deleted_at",
            "deletedAt",
            "deleted_by",
            "deletedBy",
            "delete_reason",
            "deleteReason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            DriveId,
            DriveName,
            DriveDeleted,
            NodeId,
            Owner,
            Tags,
            SizeBytes,
            Name,
            Kind,
            ScheduleId,
            CreatedAt,
            CreatedBy,
            ExpiresAt,
            ExclusiveBytes,
            DeletedAt,
            DeletedBy,
            DeleteReason,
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
                            "driveId" | "drive_id" => Ok(GeneratedField::DriveId),
                            "driveName" | "drive_name" => Ok(GeneratedField::DriveName),
                            "driveDeleted" | "drive_deleted" => Ok(GeneratedField::DriveDeleted),
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "owner" => Ok(GeneratedField::Owner),
                            "tags" => Ok(GeneratedField::Tags),
                            "sizeBytes" | "size_bytes" => Ok(GeneratedField::SizeBytes),
                            "name" => Ok(GeneratedField::Name),
                            "kind" => Ok(GeneratedField::Kind),
                            "scheduleId" | "schedule_id" => Ok(GeneratedField::ScheduleId),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "createdBy" | "created_by" => Ok(GeneratedField::CreatedBy),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "exclusiveBytes" | "exclusive_bytes" => Ok(GeneratedField::ExclusiveBytes),
                            "deletedAt" | "deleted_at" => Ok(GeneratedField::DeletedAt),
                            "deletedBy" | "deleted_by" => Ok(GeneratedField::DeletedBy),
                            "deleteReason" | "delete_reason" => Ok(GeneratedField::DeleteReason),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DriveSnapshot;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.DriveSnapshot")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DriveSnapshot, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut drive_id__ = None;
                let mut drive_name__ = None;
                let mut drive_deleted__ = None;
                let mut node_id__ = None;
                let mut owner__ = None;
                let mut tags__ = None;
                let mut size_bytes__ = None;
                let mut name__ = None;
                let mut kind__ = None;
                let mut schedule_id__ = None;
                let mut created_at__ = None;
                let mut created_by__ = None;
                let mut expires_at__ = None;
                let mut exclusive_bytes__ = None;
                let mut deleted_at__ = None;
                let mut deleted_by__ = None;
                let mut delete_reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DriveId => {
                            if drive_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("driveId"));
                            }
                            drive_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DriveName => {
                            if drive_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("driveName"));
                            }
                            drive_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DriveDeleted => {
                            if drive_deleted__.is_some() {
                                return Err(serde::de::Error::duplicate_field("driveDeleted"));
                            }
                            drive_deleted__ = Some(map_.next_value()?);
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
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SizeBytes => {
                            if size_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sizeBytes"));
                            }
                            size_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScheduleId => {
                            if schedule_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scheduleId"));
                            }
                            schedule_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedBy => {
                            if created_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdBy"));
                            }
                            created_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExclusiveBytes => {
                            if exclusive_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exclusiveBytes"));
                            }
                            exclusive_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::DeletedAt => {
                            if deleted_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deletedAt"));
                            }
                            deleted_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DeletedBy => {
                            if deleted_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deletedBy"));
                            }
                            deleted_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DeleteReason => {
                            if delete_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deleteReason"));
                            }
                            delete_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DriveSnapshot {
                    id: id__.unwrap_or_default(),
                    drive_id: drive_id__.unwrap_or_default(),
                    drive_name: drive_name__.unwrap_or_default(),
                    drive_deleted: drive_deleted__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    size_bytes: size_bytes__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    schedule_id: schedule_id__.unwrap_or_default(),
                    created_at: created_at__.unwrap_or_default(),
                    created_by: created_by__.unwrap_or_default(),
                    expires_at: expires_at__.unwrap_or_default(),
                    exclusive_bytes: exclusive_bytes__.unwrap_or_default(),
                    deleted_at: deleted_at__.unwrap_or_default(),
                    deleted_by: deleted_by__.unwrap_or_default(),
                    delete_reason: delete_reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.DriveSnapshot", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DriveSnapshotSchedule {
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
        if !self.drive_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if self.all {
            len += 1;
        }
        if !self.interval.is_empty() {
            len += 1;
        }
        if !self.offset.is_empty() {
            len += 1;
        }
        if self.keep != 0 {
            len += 1;
        }
        if !self.max_age.is_empty() {
            len += 1;
        }
        if self.snapshot_space_bytes != 0 {
            len += 1;
        }
        if self.enabled {
            len += 1;
        }
        if !self.created_by.is_empty() {
            len += 1;
        }
        if !self.created_at.is_empty() {
            len += 1;
        }
        if !self.updated_at.is_empty() {
            len += 1;
        }
        if !self.last_run_at.is_empty() {
            len += 1;
        }
        if !self.last_error.is_empty() {
            len += 1;
        }
        if !self.next_run_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.DriveSnapshotSchedule", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.drive_id.is_empty() {
            struct_ser.serialize_field("drive_id", &self.drive_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if self.all {
            struct_ser.serialize_field("all", &self.all)?;
        }
        if !self.interval.is_empty() {
            struct_ser.serialize_field("interval", &self.interval)?;
        }
        if !self.offset.is_empty() {
            struct_ser.serialize_field("offset", &self.offset)?;
        }
        if self.keep != 0 {
            struct_ser.serialize_field("keep", &self.keep)?;
        }
        if !self.max_age.is_empty() {
            struct_ser.serialize_field("max_age", &self.max_age)?;
        }
        if self.snapshot_space_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("snapshot_space_bytes", ToString::to_string(&self.snapshot_space_bytes).as_str())?;
        }
        if self.enabled {
            struct_ser.serialize_field("enabled", &self.enabled)?;
        }
        if !self.created_by.is_empty() {
            struct_ser.serialize_field("created_by", &self.created_by)?;
        }
        if !self.created_at.is_empty() {
            struct_ser.serialize_field("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_empty() {
            struct_ser.serialize_field("updated_at", &self.updated_at)?;
        }
        if !self.last_run_at.is_empty() {
            struct_ser.serialize_field("last_run_at", &self.last_run_at)?;
        }
        if !self.last_error.is_empty() {
            struct_ser.serialize_field("last_error", &self.last_error)?;
        }
        if !self.next_run_at.is_empty() {
            struct_ser.serialize_field("next_run_at", &self.next_run_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DriveSnapshotSchedule {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "drive_id",
            "driveId",
            "owner",
            "tags",
            "all",
            "interval",
            "offset",
            "keep",
            "max_age",
            "maxAge",
            "snapshot_space_bytes",
            "snapshotSpaceBytes",
            "enabled",
            "created_by",
            "createdBy",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "last_run_at",
            "lastRunAt",
            "last_error",
            "lastError",
            "next_run_at",
            "nextRunAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            DriveId,
            Owner,
            Tags,
            All,
            Interval,
            Offset,
            Keep,
            MaxAge,
            SnapshotSpaceBytes,
            Enabled,
            CreatedBy,
            CreatedAt,
            UpdatedAt,
            LastRunAt,
            LastError,
            NextRunAt,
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
                            "driveId" | "drive_id" => Ok(GeneratedField::DriveId),
                            "owner" => Ok(GeneratedField::Owner),
                            "tags" => Ok(GeneratedField::Tags),
                            "all" => Ok(GeneratedField::All),
                            "interval" => Ok(GeneratedField::Interval),
                            "offset" => Ok(GeneratedField::Offset),
                            "keep" => Ok(GeneratedField::Keep),
                            "maxAge" | "max_age" => Ok(GeneratedField::MaxAge),
                            "snapshotSpaceBytes" | "snapshot_space_bytes" => Ok(GeneratedField::SnapshotSpaceBytes),
                            "enabled" => Ok(GeneratedField::Enabled),
                            "createdBy" | "created_by" => Ok(GeneratedField::CreatedBy),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "lastRunAt" | "last_run_at" => Ok(GeneratedField::LastRunAt),
                            "lastError" | "last_error" => Ok(GeneratedField::LastError),
                            "nextRunAt" | "next_run_at" => Ok(GeneratedField::NextRunAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DriveSnapshotSchedule;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.DriveSnapshotSchedule")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DriveSnapshotSchedule, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut drive_id__ = None;
                let mut owner__ = None;
                let mut tags__ = None;
                let mut all__ = None;
                let mut interval__ = None;
                let mut offset__ = None;
                let mut keep__ = None;
                let mut max_age__ = None;
                let mut snapshot_space_bytes__ = None;
                let mut enabled__ = None;
                let mut created_by__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut last_run_at__ = None;
                let mut last_error__ = None;
                let mut next_run_at__ = None;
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
                        GeneratedField::DriveId => {
                            if drive_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("driveId"));
                            }
                            drive_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::All => {
                            if all__.is_some() {
                                return Err(serde::de::Error::duplicate_field("all"));
                            }
                            all__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Offset => {
                            if offset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("offset"));
                            }
                            offset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Keep => {
                            if keep__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keep"));
                            }
                            keep__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxAge => {
                            if max_age__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxAge"));
                            }
                            max_age__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SnapshotSpaceBytes => {
                            if snapshot_space_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotSpaceBytes"));
                            }
                            snapshot_space_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Enabled => {
                            if enabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enabled"));
                            }
                            enabled__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedBy => {
                            if created_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdBy"));
                            }
                            created_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastRunAt => {
                            if last_run_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastRunAt"));
                            }
                            last_run_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastError => {
                            if last_error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastError"));
                            }
                            last_error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextRunAt => {
                            if next_run_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextRunAt"));
                            }
                            next_run_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DriveSnapshotSchedule {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    drive_id: drive_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    all: all__.unwrap_or_default(),
                    interval: interval__.unwrap_or_default(),
                    offset: offset__.unwrap_or_default(),
                    keep: keep__.unwrap_or_default(),
                    max_age: max_age__.unwrap_or_default(),
                    snapshot_space_bytes: snapshot_space_bytes__.unwrap_or_default(),
                    enabled: enabled__.unwrap_or_default(),
                    created_by: created_by__.unwrap_or_default(),
                    created_at: created_at__.unwrap_or_default(),
                    updated_at: updated_at__.unwrap_or_default(),
                    last_run_at: last_run_at__.unwrap_or_default(),
                    last_error: last_error__.unwrap_or_default(),
                    next_run_at: next_run_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.DriveSnapshotSchedule", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ExecVmRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.cmd.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ExecVmRequest", len)?;
        if !self.cmd.is_empty() {
            struct_ser.serialize_field("cmd", &self.cmd)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ExecVmRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "cmd",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Cmd,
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
                            "cmd" => Ok(GeneratedField::Cmd),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ExecVmRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ExecVmRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ExecVmRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut cmd__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Cmd => {
                            if cmd__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cmd"));
                            }
                            cmd__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ExecVmRequest {
                    cmd: cmd__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ExecVmRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ExecVmResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.exit_code.is_some() {
            len += 1;
        }
        if !self.stdout.is_empty() {
            len += 1;
        }
        if !self.stderr.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ExecVmResponse", len)?;
        if let Some(v) = self.exit_code.as_ref() {
            struct_ser.serialize_field("exit_code", v)?;
        }
        if !self.stdout.is_empty() {
            struct_ser.serialize_field("stdout", &self.stdout)?;
        }
        if !self.stderr.is_empty() {
            struct_ser.serialize_field("stderr", &self.stderr)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ExecVmResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "exit_code",
            "exitCode",
            "stdout",
            "stderr",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ExitCode,
            Stdout,
            Stderr,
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
                            "exitCode" | "exit_code" => Ok(GeneratedField::ExitCode),
                            "stdout" => Ok(GeneratedField::Stdout),
                            "stderr" => Ok(GeneratedField::Stderr),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ExecVmResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ExecVmResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ExecVmResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut exit_code__ = None;
                let mut stdout__ = None;
                let mut stderr__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ExitCode => {
                            if exit_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exitCode"));
                            }
                            exit_code__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Stdout => {
                            if stdout__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stdout"));
                            }
                            stdout__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Stderr => {
                            if stderr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stderr"));
                            }
                            stderr__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ExecVmResponse {
                    exit_code: exit_code__,
                    stdout: stdout__.unwrap_or_default(),
                    stderr: stderr__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ExecVmResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ExtendRemoteDeviceLeaseRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.lease_id.is_empty() {
            len += 1;
        }
        if self.ttl_sec != 0 {
            len += 1;
        }
        if !self.expires_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ExtendRemoteDeviceLeaseRequest", len)?;
        if !self.lease_id.is_empty() {
            struct_ser.serialize_field("lease_id", &self.lease_id)?;
        }
        if self.ttl_sec != 0 {
            struct_ser.serialize_field("ttl_sec", &self.ttl_sec)?;
        }
        if !self.expires_at.is_empty() {
            struct_ser.serialize_field("expires_at", &self.expires_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ExtendRemoteDeviceLeaseRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "lease_id",
            "leaseId",
            "ttl_sec",
            "ttlSec",
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            LeaseId,
            TtlSec,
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
                            "leaseId" | "lease_id" => Ok(GeneratedField::LeaseId),
                            "ttlSec" | "ttl_sec" => Ok(GeneratedField::TtlSec),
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
            type Value = ExtendRemoteDeviceLeaseRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ExtendRemoteDeviceLeaseRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ExtendRemoteDeviceLeaseRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut lease_id__ = None;
                let mut ttl_sec__ = None;
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::LeaseId => {
                            if lease_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leaseId"));
                            }
                            lease_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TtlSec => {
                            if ttl_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ttlSec"));
                            }
                            ttl_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ExtendRemoteDeviceLeaseRequest {
                    lease_id: lease_id__.unwrap_or_default(),
                    ttl_sec: ttl_sec__.unwrap_or_default(),
                    expires_at: expires_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ExtendRemoteDeviceLeaseRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for FirewallRule {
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
        if !self.direction.is_empty() {
            len += 1;
        }
        if !self.action.is_empty() {
            len += 1;
        }
        if self.protocol.is_some() {
            len += 1;
        }
        if self.port != 0 {
            len += 1;
        }
        if self.port_end != 0 {
            len += 1;
        }
        if !self.cidr.is_empty() {
            len += 1;
        }
        if !self.target_net_id.is_empty() {
            len += 1;
        }
        if self.priority != 0 {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.FirewallRule", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.direction.is_empty() {
            struct_ser.serialize_field("direction", &self.direction)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.protocol.as_ref() {
            struct_ser.serialize_field("protocol", v)?;
        }
        if self.port != 0 {
            struct_ser.serialize_field("port", &self.port)?;
        }
        if self.port_end != 0 {
            struct_ser.serialize_field("port_end", &self.port_end)?;
        }
        if !self.cidr.is_empty() {
            struct_ser.serialize_field("cidr", &self.cidr)?;
        }
        if !self.target_net_id.is_empty() {
            struct_ser.serialize_field("target_net_id", &self.target_net_id)?;
        }
        if self.priority != 0 {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for FirewallRule {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "direction",
            "action",
            "protocol",
            "port",
            "port_end",
            "portEnd",
            "cidr",
            "target_net_id",
            "targetNetId",
            "priority",
            "description",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Direction,
            Action,
            Protocol,
            Port,
            PortEnd,
            Cidr,
            TargetNetId,
            Priority,
            Description,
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
                            "direction" => Ok(GeneratedField::Direction),
                            "action" => Ok(GeneratedField::Action),
                            "protocol" => Ok(GeneratedField::Protocol),
                            "port" => Ok(GeneratedField::Port),
                            "portEnd" | "port_end" => Ok(GeneratedField::PortEnd),
                            "cidr" => Ok(GeneratedField::Cidr),
                            "targetNetId" | "target_net_id" => Ok(GeneratedField::TargetNetId),
                            "priority" => Ok(GeneratedField::Priority),
                            "description" => Ok(GeneratedField::Description),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = FirewallRule;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.FirewallRule")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<FirewallRule, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut direction__ = None;
                let mut action__ = None;
                let mut protocol__ = None;
                let mut port__ = None;
                let mut port_end__ = None;
                let mut cidr__ = None;
                let mut target_net_id__ = None;
                let mut priority__ = None;
                let mut description__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Direction => {
                            if direction__.is_some() {
                                return Err(serde::de::Error::duplicate_field("direction"));
                            }
                            direction__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Protocol => {
                            if protocol__.is_some() {
                                return Err(serde::de::Error::duplicate_field("protocol"));
                            }
                            protocol__ = map_.next_value()?;
                        }
                        GeneratedField::Port => {
                            if port__.is_some() {
                                return Err(serde::de::Error::duplicate_field("port"));
                            }
                            port__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PortEnd => {
                            if port_end__.is_some() {
                                return Err(serde::de::Error::duplicate_field("portEnd"));
                            }
                            port_end__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Cidr => {
                            if cidr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cidr"));
                            }
                            cidr__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetNetId => {
                            if target_net_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetNetId"));
                            }
                            target_net_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(FirewallRule {
                    id: id__.unwrap_or_default(),
                    direction: direction__.unwrap_or_default(),
                    action: action__.unwrap_or_default(),
                    protocol: protocol__,
                    port: port__.unwrap_or_default(),
                    port_end: port_end__.unwrap_or_default(),
                    cidr: cidr__.unwrap_or_default(),
                    target_net_id: target_net_id__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.FirewallRule", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for HostDevice {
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
        if !self.host_path.is_empty() {
            len += 1;
        }
        if !self.container_path.is_empty() {
            len += 1;
        }
        if !self.permissions.is_empty() {
            len += 1;
        }
        if self.gid != 0 {
            len += 1;
        }
        if !self.vm_id.is_empty() {
            len += 1;
        }
        if !self.created_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.HostDevice", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.host_path.is_empty() {
            struct_ser.serialize_field("host_path", &self.host_path)?;
        }
        if !self.container_path.is_empty() {
            struct_ser.serialize_field("container_path", &self.container_path)?;
        }
        if !self.permissions.is_empty() {
            struct_ser.serialize_field("permissions", &self.permissions)?;
        }
        if self.gid != 0 {
            struct_ser.serialize_field("gid", &self.gid)?;
        }
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        if !self.created_at.is_empty() {
            struct_ser.serialize_field("created_at", &self.created_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HostDevice {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "host_path",
            "hostPath",
            "container_path",
            "containerPath",
            "permissions",
            "gid",
            "vm_id",
            "vmId",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            HostPath,
            ContainerPath,
            Permissions,
            Gid,
            VmId,
            CreatedAt,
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
                            "hostPath" | "host_path" => Ok(GeneratedField::HostPath),
                            "containerPath" | "container_path" => Ok(GeneratedField::ContainerPath),
                            "permissions" => Ok(GeneratedField::Permissions),
                            "gid" => Ok(GeneratedField::Gid),
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = HostDevice;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.HostDevice")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HostDevice, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut host_path__ = None;
                let mut container_path__ = None;
                let mut permissions__ = None;
                let mut gid__ = None;
                let mut vm_id__ = None;
                let mut created_at__ = None;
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
                        GeneratedField::HostPath => {
                            if host_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hostPath"));
                            }
                            host_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContainerPath => {
                            if container_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("containerPath"));
                            }
                            container_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Permissions => {
                            if permissions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("permissions"));
                            }
                            permissions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Gid => {
                            if gid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gid"));
                            }
                            gid__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(HostDevice {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    host_path: host_path__.unwrap_or_default(),
                    container_path: container_path__.unwrap_or_default(),
                    permissions: permissions__.unwrap_or_default(),
                    gid: gid__.unwrap_or_default(),
                    vm_id: vm_id__.unwrap_or_default(),
                    created_at: created_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.HostDevice", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ImagePullResult {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        if !self.pulled_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ImagePullResult", len)?;
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if !self.pulled_at.is_empty() {
            struct_ser.serialize_field("pulled_at", &self.pulled_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ImagePullResult {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ref",
            "id",
            "source",
            "pulled_at",
            "pulledAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Ref,
            Id,
            Source,
            PulledAt,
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
                            "ref" => Ok(GeneratedField::Ref),
                            "id" => Ok(GeneratedField::Id),
                            "source" => Ok(GeneratedField::Source),
                            "pulledAt" | "pulled_at" => Ok(GeneratedField::PulledAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImagePullResult;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ImagePullResult")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ImagePullResult, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#ref__ = None;
                let mut id__ = None;
                let mut source__ = None;
                let mut pulled_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PulledAt => {
                            if pulled_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pulledAt"));
                            }
                            pulled_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ImagePullResult {
                    r#ref: r#ref__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                    pulled_at: pulled_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ImagePullResult", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ImageTask {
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
        if !self.op.is_empty() {
            len += 1;
        }
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.peer.is_empty() {
            len += 1;
        }
        if !self.link.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if self.result.is_some() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if !self.started_at.is_empty() {
            len += 1;
        }
        if !self.finished_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ImageTask", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.op.is_empty() {
            struct_ser.serialize_field("op", &self.op)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.peer.is_empty() {
            struct_ser.serialize_field("peer", &self.peer)?;
        }
        if !self.link.is_empty() {
            struct_ser.serialize_field("link", &self.link)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if let Some(v) = self.result.as_ref() {
            struct_ser.serialize_field("result", v)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if !self.started_at.is_empty() {
            struct_ser.serialize_field("started_at", &self.started_at)?;
        }
        if !self.finished_at.is_empty() {
            struct_ser.serialize_field("finished_at", &self.finished_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ImageTask {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "op",
            "ref",
            "peer",
            "link",
            "status",
            "result",
            "error",
            "started_at",
            "startedAt",
            "finished_at",
            "finishedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Op,
            Ref,
            Peer,
            Link,
            Status,
            Result,
            Error,
            StartedAt,
            FinishedAt,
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
                            "op" => Ok(GeneratedField::Op),
                            "ref" => Ok(GeneratedField::Ref),
                            "peer" => Ok(GeneratedField::Peer),
                            "link" => Ok(GeneratedField::Link),
                            "status" => Ok(GeneratedField::Status),
                            "result" => Ok(GeneratedField::Result),
                            "error" => Ok(GeneratedField::Error),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
                            "finishedAt" | "finished_at" => Ok(GeneratedField::FinishedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ImageTask;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ImageTask")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ImageTask, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut op__ = None;
                let mut r#ref__ = None;
                let mut peer__ = None;
                let mut link__ = None;
                let mut status__ = None;
                let mut result__ = None;
                let mut error__ = None;
                let mut started_at__ = None;
                let mut finished_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Op => {
                            if op__.is_some() {
                                return Err(serde::de::Error::duplicate_field("op"));
                            }
                            op__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Peer => {
                            if peer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("peer"));
                            }
                            peer__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Link => {
                            if link__.is_some() {
                                return Err(serde::de::Error::duplicate_field("link"));
                            }
                            link__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Result => {
                            if result__.is_some() {
                                return Err(serde::de::Error::duplicate_field("result"));
                            }
                            result__ = map_.next_value()?;
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartedAt => {
                            if started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startedAt"));
                            }
                            started_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FinishedAt => {
                            if finished_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("finishedAt"));
                            }
                            finished_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ImageTask {
                    id: id__.unwrap_or_default(),
                    op: op__.unwrap_or_default(),
                    r#ref: r#ref__.unwrap_or_default(),
                    peer: peer__.unwrap_or_default(),
                    link: link__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    result: result__,
                    error: error__.unwrap_or_default(),
                    started_at: started_at__.unwrap_or_default(),
                    finished_at: finished_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ImageTask", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Job {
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
        if !self.owner.is_empty() {
            len += 1;
        }
        if self.priority != 0 {
            len += 1;
        }
        if self.position != 0 {
            len += 1;
        }
        if self.attempt != 0 {
            len += 1;
        }
        if !self.retry_of.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.server_key.is_empty() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if self.cancel_requested {
            len += 1;
        }
        if !self.submitted_at.is_empty() {
            len += 1;
        }
        if !self.started_at.is_empty() {
            len += 1;
        }
        if !self.finished_at.is_empty() {
            len += 1;
        }
        if self.spec.is_some() {
            len += 1;
        }
        if self.run.is_some() {
            len += 1;
        }
        if !self.waiting_for.is_empty() {
            len += 1;
        }
        if !self.waiting_since.is_empty() {
            len += 1;
        }
        if self.start_wait.is_some() {
            len += 1;
        }
        if !self.hold.is_empty() {
            len += 1;
        }
        if !self.dependencies.is_empty() {
            len += 1;
        }
        if !self.dependency_wait.is_empty() {
            len += 1;
        }
        if !self.warnings.is_empty() {
            len += 1;
        }
        if !self.spans.is_empty() {
            len += 1;
        }
        if self.progress.is_some() {
            len += 1;
        }
        if self.pause_pending.is_some() {
            len += 1;
        }
        if self.lease_for.is_some() {
            len += 1;
        }
        if self.sink_receipt.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.Job", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if self.priority != 0 {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if self.position != 0 {
            struct_ser.serialize_field("position", &self.position)?;
        }
        if self.attempt != 0 {
            struct_ser.serialize_field("attempt", &self.attempt)?;
        }
        if !self.retry_of.is_empty() {
            struct_ser.serialize_field("retry_of", &self.retry_of)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.server_key.is_empty() {
            struct_ser.serialize_field("server_key", &self.server_key)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if self.cancel_requested {
            struct_ser.serialize_field("cancel_requested", &self.cancel_requested)?;
        }
        if !self.submitted_at.is_empty() {
            struct_ser.serialize_field("submitted_at", &self.submitted_at)?;
        }
        if !self.started_at.is_empty() {
            struct_ser.serialize_field("started_at", &self.started_at)?;
        }
        if !self.finished_at.is_empty() {
            struct_ser.serialize_field("finished_at", &self.finished_at)?;
        }
        if let Some(v) = self.spec.as_ref() {
            struct_ser.serialize_field("spec", v)?;
        }
        if let Some(v) = self.run.as_ref() {
            struct_ser.serialize_field("run", v)?;
        }
        if !self.waiting_for.is_empty() {
            struct_ser.serialize_field("waiting_for", &self.waiting_for)?;
        }
        if !self.waiting_since.is_empty() {
            struct_ser.serialize_field("waiting_since", &self.waiting_since)?;
        }
        if let Some(v) = self.start_wait.as_ref() {
            struct_ser.serialize_field("start_wait", v)?;
        }
        if !self.hold.is_empty() {
            struct_ser.serialize_field("hold", &self.hold)?;
        }
        if !self.dependencies.is_empty() {
            struct_ser.serialize_field("dependencies", &self.dependencies)?;
        }
        if !self.dependency_wait.is_empty() {
            struct_ser.serialize_field("dependency_wait", &self.dependency_wait)?;
        }
        if !self.warnings.is_empty() {
            struct_ser.serialize_field("warnings", &self.warnings)?;
        }
        if !self.spans.is_empty() {
            struct_ser.serialize_field("spans", &self.spans)?;
        }
        if let Some(v) = self.progress.as_ref() {
            struct_ser.serialize_field("progress", v)?;
        }
        if let Some(v) = self.pause_pending.as_ref() {
            struct_ser.serialize_field("pause_pending", v)?;
        }
        if let Some(v) = self.lease_for.as_ref() {
            struct_ser.serialize_field("lease_for", v)?;
        }
        if let Some(v) = self.sink_receipt.as_ref() {
            struct_ser.serialize_field("sink_receipt", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Job {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "owner",
            "priority",
            "position",
            "attempt",
            "retry_of",
            "retryOf",
            "state",
            "server_key",
            "serverKey",
            "error",
            "cancel_requested",
            "cancelRequested",
            "submitted_at",
            "submittedAt",
            "started_at",
            "startedAt",
            "finished_at",
            "finishedAt",
            "spec",
            "run",
            "waiting_for",
            "waitingFor",
            "waiting_since",
            "waitingSince",
            "start_wait",
            "startWait",
            "hold",
            "dependencies",
            "dependency_wait",
            "dependencyWait",
            "warnings",
            "spans",
            "progress",
            "pause_pending",
            "pausePending",
            "lease_for",
            "leaseFor",
            "sink_receipt",
            "sinkReceipt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Owner,
            Priority,
            Position,
            Attempt,
            RetryOf,
            State,
            ServerKey,
            Error,
            CancelRequested,
            SubmittedAt,
            StartedAt,
            FinishedAt,
            Spec,
            Run,
            WaitingFor,
            WaitingSince,
            StartWait,
            Hold,
            Dependencies,
            DependencyWait,
            Warnings,
            Spans,
            Progress,
            PausePending,
            LeaseFor,
            SinkReceipt,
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
                            "owner" => Ok(GeneratedField::Owner),
                            "priority" => Ok(GeneratedField::Priority),
                            "position" => Ok(GeneratedField::Position),
                            "attempt" => Ok(GeneratedField::Attempt),
                            "retryOf" | "retry_of" => Ok(GeneratedField::RetryOf),
                            "state" => Ok(GeneratedField::State),
                            "serverKey" | "server_key" => Ok(GeneratedField::ServerKey),
                            "error" => Ok(GeneratedField::Error),
                            "cancelRequested" | "cancel_requested" => Ok(GeneratedField::CancelRequested),
                            "submittedAt" | "submitted_at" => Ok(GeneratedField::SubmittedAt),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
                            "finishedAt" | "finished_at" => Ok(GeneratedField::FinishedAt),
                            "spec" => Ok(GeneratedField::Spec),
                            "run" => Ok(GeneratedField::Run),
                            "waitingFor" | "waiting_for" => Ok(GeneratedField::WaitingFor),
                            "waitingSince" | "waiting_since" => Ok(GeneratedField::WaitingSince),
                            "startWait" | "start_wait" => Ok(GeneratedField::StartWait),
                            "hold" => Ok(GeneratedField::Hold),
                            "dependencies" => Ok(GeneratedField::Dependencies),
                            "dependencyWait" | "dependency_wait" => Ok(GeneratedField::DependencyWait),
                            "warnings" => Ok(GeneratedField::Warnings),
                            "spans" => Ok(GeneratedField::Spans),
                            "progress" => Ok(GeneratedField::Progress),
                            "pausePending" | "pause_pending" => Ok(GeneratedField::PausePending),
                            "leaseFor" | "lease_for" => Ok(GeneratedField::LeaseFor),
                            "sinkReceipt" | "sink_receipt" => Ok(GeneratedField::SinkReceipt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Job;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.Job")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Job, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut owner__ = None;
                let mut priority__ = None;
                let mut position__ = None;
                let mut attempt__ = None;
                let mut retry_of__ = None;
                let mut state__ = None;
                let mut server_key__ = None;
                let mut error__ = None;
                let mut cancel_requested__ = None;
                let mut submitted_at__ = None;
                let mut started_at__ = None;
                let mut finished_at__ = None;
                let mut spec__ = None;
                let mut run__ = None;
                let mut waiting_for__ = None;
                let mut waiting_since__ = None;
                let mut start_wait__ = None;
                let mut hold__ = None;
                let mut dependencies__ = None;
                let mut dependency_wait__ = None;
                let mut warnings__ = None;
                let mut spans__ = None;
                let mut progress__ = None;
                let mut pause_pending__ = None;
                let mut lease_for__ = None;
                let mut sink_receipt__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Position => {
                            if position__.is_some() {
                                return Err(serde::de::Error::duplicate_field("position"));
                            }
                            position__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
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
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ServerKey => {
                            if server_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("serverKey"));
                            }
                            server_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CancelRequested => {
                            if cancel_requested__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cancelRequested"));
                            }
                            cancel_requested__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SubmittedAt => {
                            if submitted_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("submittedAt"));
                            }
                            submitted_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartedAt => {
                            if started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startedAt"));
                            }
                            started_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FinishedAt => {
                            if finished_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("finishedAt"));
                            }
                            finished_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Spec => {
                            if spec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("spec"));
                            }
                            spec__ = map_.next_value()?;
                        }
                        GeneratedField::Run => {
                            if run__.is_some() {
                                return Err(serde::de::Error::duplicate_field("run"));
                            }
                            run__ = map_.next_value()?;
                        }
                        GeneratedField::WaitingFor => {
                            if waiting_for__.is_some() {
                                return Err(serde::de::Error::duplicate_field("waitingFor"));
                            }
                            waiting_for__ = Some(map_.next_value()?);
                        }
                        GeneratedField::WaitingSince => {
                            if waiting_since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("waitingSince"));
                            }
                            waiting_since__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartWait => {
                            if start_wait__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startWait"));
                            }
                            start_wait__ = map_.next_value()?;
                        }
                        GeneratedField::Hold => {
                            if hold__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hold"));
                            }
                            hold__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Dependencies => {
                            if dependencies__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dependencies"));
                            }
                            dependencies__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DependencyWait => {
                            if dependency_wait__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dependencyWait"));
                            }
                            dependency_wait__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Warnings => {
                            if warnings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("warnings"));
                            }
                            warnings__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Spans => {
                            if spans__.is_some() {
                                return Err(serde::de::Error::duplicate_field("spans"));
                            }
                            spans__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Progress => {
                            if progress__.is_some() {
                                return Err(serde::de::Error::duplicate_field("progress"));
                            }
                            progress__ = map_.next_value()?;
                        }
                        GeneratedField::PausePending => {
                            if pause_pending__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pausePending"));
                            }
                            pause_pending__ = map_.next_value()?;
                        }
                        GeneratedField::LeaseFor => {
                            if lease_for__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leaseFor"));
                            }
                            lease_for__ = map_.next_value()?;
                        }
                        GeneratedField::SinkReceipt => {
                            if sink_receipt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sinkReceipt"));
                            }
                            sink_receipt__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Job {
                    id: id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    position: position__.unwrap_or_default(),
                    attempt: attempt__.unwrap_or_default(),
                    retry_of: retry_of__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    server_key: server_key__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    cancel_requested: cancel_requested__.unwrap_or_default(),
                    submitted_at: submitted_at__.unwrap_or_default(),
                    started_at: started_at__.unwrap_or_default(),
                    finished_at: finished_at__.unwrap_or_default(),
                    spec: spec__,
                    run: run__,
                    waiting_for: waiting_for__.unwrap_or_default(),
                    waiting_since: waiting_since__.unwrap_or_default(),
                    start_wait: start_wait__,
                    hold: hold__.unwrap_or_default(),
                    dependencies: dependencies__.unwrap_or_default(),
                    dependency_wait: dependency_wait__.unwrap_or_default(),
                    warnings: warnings__.unwrap_or_default(),
                    spans: spans__.unwrap_or_default(),
                    progress: progress__,
                    pause_pending: pause_pending__,
                    lease_for: lease_for__,
                    sink_receipt: sink_receipt__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.Job", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for JobBuild {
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
        if !self.repo.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.params.is_empty() {
            len += 1;
        }
        if self.timeout_min != 0 {
            len += 1;
        }
        if self.memory_gib != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobBuild", len)?;
        if !self.profile.is_empty() {
            struct_ser.serialize_field("profile", &self.profile)?;
        }
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.params.is_empty() {
            struct_ser.serialize_field("params", &self.params)?;
        }
        if self.timeout_min != 0 {
            struct_ser.serialize_field("timeout_min", &self.timeout_min)?;
        }
        if self.memory_gib != 0 {
            struct_ser.serialize_field("memory_gib", &self.memory_gib)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobBuild {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "profile",
            "repo",
            "url",
            "ref",
            "params",
            "timeout_min",
            "timeoutMin",
            "memory_gib",
            "memoryGib",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Profile,
            Repo,
            Url,
            Ref,
            Params,
            TimeoutMin,
            MemoryGib,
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
                            "repo" => Ok(GeneratedField::Repo),
                            "url" => Ok(GeneratedField::Url),
                            "ref" => Ok(GeneratedField::Ref),
                            "params" => Ok(GeneratedField::Params),
                            "timeoutMin" | "timeout_min" => Ok(GeneratedField::TimeoutMin),
                            "memoryGib" | "memory_gib" => Ok(GeneratedField::MemoryGib),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobBuild;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobBuild")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobBuild, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut profile__ = None;
                let mut repo__ = None;
                let mut url__ = None;
                let mut r#ref__ = None;
                let mut params__ = None;
                let mut timeout_min__ = None;
                let mut memory_gib__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Profile => {
                            if profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profile"));
                            }
                            profile__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Params => {
                            if params__.is_some() {
                                return Err(serde::de::Error::duplicate_field("params"));
                            }
                            params__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::TimeoutMin => {
                            if timeout_min__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timeoutMin"));
                            }
                            timeout_min__ = 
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobBuild {
                    profile: profile__.unwrap_or_default(),
                    repo: repo__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    r#ref: r#ref__.unwrap_or_default(),
                    params: params__.unwrap_or_default(),
                    timeout_min: timeout_min__.unwrap_or_default(),
                    memory_gib: memory_gib__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobBuild", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobDependency {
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
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.latest.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobDependency", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.latest.is_empty() {
            struct_ser.serialize_field("latest", &self.latest)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobDependency {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "state",
            "latest",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            State,
            Latest,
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
                            "state" => Ok(GeneratedField::State),
                            "latest" => Ok(GeneratedField::Latest),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobDependency;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobDependency")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobDependency, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut state__ = None;
                let mut latest__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Latest => {
                            if latest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("latest"));
                            }
                            latest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobDependency {
                    id: id__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    latest: latest__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobDependency", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for JobGuards {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.min_mem_available_gib.is_some() {
            len += 1;
        }
        if self.step_timeout_min != 0. {
            len += 1;
        }
        if self.job_timeout_min != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobGuards", len)?;
        if let Some(v) = self.min_mem_available_gib.as_ref() {
            struct_ser.serialize_field("min_mem_available_gib", v)?;
        }
        if self.step_timeout_min != 0. {
            struct_ser.serialize_field("step_timeout_min", &self.step_timeout_min)?;
        }
        if self.job_timeout_min != 0. {
            struct_ser.serialize_field("job_timeout_min", &self.job_timeout_min)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobGuards {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "min_mem_available_gib",
            "minMemAvailableGib",
            "step_timeout_min",
            "stepTimeoutMin",
            "job_timeout_min",
            "jobTimeoutMin",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            MinMemAvailableGib,
            StepTimeoutMin,
            JobTimeoutMin,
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
                            "minMemAvailableGib" | "min_mem_available_gib" => Ok(GeneratedField::MinMemAvailableGib),
                            "stepTimeoutMin" | "step_timeout_min" => Ok(GeneratedField::StepTimeoutMin),
                            "jobTimeoutMin" | "job_timeout_min" => Ok(GeneratedField::JobTimeoutMin),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobGuards;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobGuards")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobGuards, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut min_mem_available_gib__ = None;
                let mut step_timeout_min__ = None;
                let mut job_timeout_min__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::MinMemAvailableGib => {
                            if min_mem_available_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("minMemAvailableGib"));
                            }
                            min_mem_available_gib__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::StepTimeoutMin => {
                            if step_timeout_min__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stepTimeoutMin"));
                            }
                            step_timeout_min__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::JobTimeoutMin => {
                            if job_timeout_min__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobTimeoutMin"));
                            }
                            job_timeout_min__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobGuards {
                    min_mem_available_gib: min_mem_available_gib__,
                    step_timeout_min: step_timeout_min__.unwrap_or_default(),
                    job_timeout_min: job_timeout_min__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobGuards", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for JobNotify {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.topic.is_empty() {
            len += 1;
        }
        if self.spans.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobNotify", len)?;
        if !self.topic.is_empty() {
            struct_ser.serialize_field("topic", &self.topic)?;
        }
        if let Some(v) = self.spans.as_ref() {
            struct_ser.serialize_field("spans", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobNotify {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "topic",
            "spans",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Topic,
            Spans,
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
                            "topic" => Ok(GeneratedField::Topic),
                            "spans" => Ok(GeneratedField::Spans),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobNotify;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobNotify")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobNotify, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut topic__ = None;
                let mut spans__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Topic => {
                            if topic__.is_some() {
                                return Err(serde::de::Error::duplicate_field("topic"));
                            }
                            topic__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Spans => {
                            if spans__.is_some() {
                                return Err(serde::de::Error::duplicate_field("spans"));
                            }
                            spans__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobNotify {
                    topic: topic__.unwrap_or_default(),
                    spans: spans__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobNotify", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for JobSpan {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.step.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if self.data.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobSpan", len)?;
        if !self.step.is_empty() {
            struct_ser.serialize_field("step", &self.step)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.data.as_ref() {
            struct_ser.serialize_field("data", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobSpan {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "step",
            "name",
            "data",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Step,
            Name,
            Data,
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
                            "step" => Ok(GeneratedField::Step),
                            "name" => Ok(GeneratedField::Name),
                            "data" => Ok(GeneratedField::Data),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobSpan;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobSpan")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobSpan, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut step__ = None;
                let mut name__ = None;
                let mut data__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Step => {
                            if step__.is_some() {
                                return Err(serde::de::Error::duplicate_field("step"));
                            }
                            step__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Data => {
                            if data__.is_some() {
                                return Err(serde::de::Error::duplicate_field("data"));
                            }
                            data__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobSpan {
                    step: step__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    data: data__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobSpan", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for JobStep {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.tool.is_empty() {
            len += 1;
        }
        if !self.args.is_empty() {
            len += 1;
        }
        if self.timeout_min != 0. {
            len += 1;
        }
        if self.stall_fail_min != 0. {
            len += 1;
        }
        if self.gpu_clocks.is_some() {
            len += 1;
        }
        if self.disk.is_some() {
            len += 1;
        }
        if !self.skip_when.is_empty() {
            len += 1;
        }
        if !self.pass_when.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobStep", len)?;
        if !self.tool.is_empty() {
            struct_ser.serialize_field("tool", &self.tool)?;
        }
        if !self.args.is_empty() {
            struct_ser.serialize_field("args", &self.args)?;
        }
        if self.timeout_min != 0. {
            struct_ser.serialize_field("timeout_min", &self.timeout_min)?;
        }
        if self.stall_fail_min != 0. {
            struct_ser.serialize_field("stall_fail_min", &self.stall_fail_min)?;
        }
        if let Some(v) = self.gpu_clocks.as_ref() {
            struct_ser.serialize_field("gpu_clocks", v)?;
        }
        if let Some(v) = self.disk.as_ref() {
            struct_ser.serialize_field("disk", v)?;
        }
        if !self.skip_when.is_empty() {
            struct_ser.serialize_field("skip_when", &self.skip_when)?;
        }
        if !self.pass_when.is_empty() {
            struct_ser.serialize_field("pass_when", &self.pass_when)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobStep {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "tool",
            "args",
            "timeout_min",
            "timeoutMin",
            "stall_fail_min",
            "stallFailMin",
            "gpu_clocks",
            "gpuClocks",
            "disk",
            "skip_when",
            "skipWhen",
            "pass_when",
            "passWhen",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Tool,
            Args,
            TimeoutMin,
            StallFailMin,
            GpuClocks,
            Disk,
            SkipWhen,
            PassWhen,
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
                            "tool" => Ok(GeneratedField::Tool),
                            "args" => Ok(GeneratedField::Args),
                            "timeoutMin" | "timeout_min" => Ok(GeneratedField::TimeoutMin),
                            "stallFailMin" | "stall_fail_min" => Ok(GeneratedField::StallFailMin),
                            "gpuClocks" | "gpu_clocks" => Ok(GeneratedField::GpuClocks),
                            "disk" => Ok(GeneratedField::Disk),
                            "skipWhen" | "skip_when" => Ok(GeneratedField::SkipWhen),
                            "passWhen" | "pass_when" => Ok(GeneratedField::PassWhen),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobStep;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobStep")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobStep, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut tool__ = None;
                let mut args__ = None;
                let mut timeout_min__ = None;
                let mut stall_fail_min__ = None;
                let mut gpu_clocks__ = None;
                let mut disk__ = None;
                let mut skip_when__ = None;
                let mut pass_when__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Tool => {
                            if tool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tool"));
                            }
                            tool__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Args => {
                            if args__.is_some() {
                                return Err(serde::de::Error::duplicate_field("args"));
                            }
                            args__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TimeoutMin => {
                            if timeout_min__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timeoutMin"));
                            }
                            timeout_min__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::StallFailMin => {
                            if stall_fail_min__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stallFailMin"));
                            }
                            stall_fail_min__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::GpuClocks => {
                            if gpu_clocks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gpuClocks"));
                            }
                            gpu_clocks__ = map_.next_value()?;
                        }
                        GeneratedField::Disk => {
                            if disk__.is_some() {
                                return Err(serde::de::Error::duplicate_field("disk"));
                            }
                            disk__ = map_.next_value()?;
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobStep {
                    tool: tool__.unwrap_or_default(),
                    args: args__.unwrap_or_default(),
                    timeout_min: timeout_min__.unwrap_or_default(),
                    stall_fail_min: stall_fail_min__.unwrap_or_default(),
                    gpu_clocks: gpu_clocks__,
                    disk: disk__,
                    skip_when: skip_when__.unwrap_or_default(),
                    pass_when: pass_when__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobStep", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for JobStepDisk {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.volume.is_empty() {
            len += 1;
        }
        if self.expect_gib != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobStepDisk", len)?;
        if !self.volume.is_empty() {
            struct_ser.serialize_field("volume", &self.volume)?;
        }
        if self.expect_gib != 0. {
            struct_ser.serialize_field("expect_gib", &self.expect_gib)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobStepDisk {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "volume",
            "expect_gib",
            "expectGib",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Volume,
            ExpectGib,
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
                            "volume" => Ok(GeneratedField::Volume),
                            "expectGib" | "expect_gib" => Ok(GeneratedField::ExpectGib),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobStepDisk;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobStepDisk")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobStepDisk, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut volume__ = None;
                let mut expect_gib__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Volume => {
                            if volume__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volume"));
                            }
                            volume__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectGib => {
                            if expect_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectGib"));
                            }
                            expect_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobStepDisk {
                    volume: volume__.unwrap_or_default(),
                    expect_gib: expect_gib__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobStepDisk", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for JobToleration {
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
        if !self.operator.is_empty() {
            len += 1;
        }
        if !self.value.is_empty() {
            len += 1;
        }
        if !self.effect.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.JobToleration", len)?;
        if !self.key.is_empty() {
            struct_ser.serialize_field("key", &self.key)?;
        }
        if !self.operator.is_empty() {
            struct_ser.serialize_field("operator", &self.operator)?;
        }
        if !self.value.is_empty() {
            struct_ser.serialize_field("value", &self.value)?;
        }
        if !self.effect.is_empty() {
            struct_ser.serialize_field("effect", &self.effect)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for JobToleration {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "key",
            "operator",
            "value",
            "effect",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Key,
            Operator,
            Value,
            Effect,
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
                            "operator" => Ok(GeneratedField::Operator),
                            "value" => Ok(GeneratedField::Value),
                            "effect" => Ok(GeneratedField::Effect),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = JobToleration;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.JobToleration")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<JobToleration, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut key__ = None;
                let mut operator__ = None;
                let mut value__ = None;
                let mut effect__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Key => {
                            if key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("key"));
                            }
                            key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Operator => {
                            if operator__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operator"));
                            }
                            operator__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Effect => {
                            if effect__.is_some() {
                                return Err(serde::de::Error::duplicate_field("effect"));
                            }
                            effect__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(JobToleration {
                    key: key__.unwrap_or_default(),
                    operator: operator__.unwrap_or_default(),
                    value: value__.unwrap_or_default(),
                    effect: effect__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.JobToleration", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for LeaseRemoteDeviceRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.vm_id.is_empty() {
            len += 1;
        }
        if !self.job_id.is_empty() {
            len += 1;
        }
        if self.ttl_sec != 0 {
            len += 1;
        }
        if !self.expires_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.LeaseRemoteDeviceRequest", len)?;
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if self.ttl_sec != 0 {
            struct_ser.serialize_field("ttl_sec", &self.ttl_sec)?;
        }
        if !self.expires_at.is_empty() {
            struct_ser.serialize_field("expires_at", &self.expires_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for LeaseRemoteDeviceRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "vm_id",
            "vmId",
            "job_id",
            "jobId",
            "ttl_sec",
            "ttlSec",
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            VmId,
            JobId,
            TtlSec,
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
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "ttlSec" | "ttl_sec" => Ok(GeneratedField::TtlSec),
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
            type Value = LeaseRemoteDeviceRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.LeaseRemoteDeviceRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<LeaseRemoteDeviceRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut vm_id__ = None;
                let mut job_id__ = None;
                let mut ttl_sec__ = None;
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TtlSec => {
                            if ttl_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ttlSec"));
                            }
                            ttl_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(LeaseRemoteDeviceRequest {
                    vm_id: vm_id__.unwrap_or_default(),
                    job_id: job_id__.unwrap_or_default(),
                    ttl_sec: ttl_sec__.unwrap_or_default(),
                    expires_at: expires_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.LeaseRemoteDeviceRequest", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for ListDriveSnapshotSchedulesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.schedules.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListDriveSnapshotSchedulesResponse", len)?;
        if !self.schedules.is_empty() {
            struct_ser.serialize_field("schedules", &self.schedules)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListDriveSnapshotSchedulesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "schedules",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Schedules,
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
                            "schedules" => Ok(GeneratedField::Schedules),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListDriveSnapshotSchedulesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListDriveSnapshotSchedulesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListDriveSnapshotSchedulesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut schedules__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Schedules => {
                            if schedules__.is_some() {
                                return Err(serde::de::Error::duplicate_field("schedules"));
                            }
                            schedules__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListDriveSnapshotSchedulesResponse {
                    schedules: schedules__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListDriveSnapshotSchedulesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListDriveSnapshotsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.snapshots.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListDriveSnapshotsResponse", len)?;
        if !self.snapshots.is_empty() {
            struct_ser.serialize_field("snapshots", &self.snapshots)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListDriveSnapshotsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshots",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Snapshots,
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
                            "snapshots" => Ok(GeneratedField::Snapshots),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListDriveSnapshotsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListDriveSnapshotsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListDriveSnapshotsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshots__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Snapshots => {
                            if snapshots__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshots"));
                            }
                            snapshots__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListDriveSnapshotsResponse {
                    snapshots: snapshots__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListDriveSnapshotsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListHostDevicesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.devices.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListHostDevicesResponse", len)?;
        if !self.devices.is_empty() {
            struct_ser.serialize_field("devices", &self.devices)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListHostDevicesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "devices",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Devices,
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
                            "devices" => Ok(GeneratedField::Devices),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListHostDevicesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListHostDevicesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListHostDevicesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut devices__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Devices => {
                            if devices__.is_some() {
                                return Err(serde::de::Error::duplicate_field("devices"));
                            }
                            devices__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListHostDevicesResponse {
                    devices: devices__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListHostDevicesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListImageTasksResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.tasks.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListImageTasksResponse", len)?;
        if !self.tasks.is_empty() {
            struct_ser.serialize_field("tasks", &self.tasks)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListImageTasksResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "tasks",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Tasks,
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
                            "tasks" => Ok(GeneratedField::Tasks),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListImageTasksResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListImageTasksResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListImageTasksResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut tasks__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Tasks => {
                            if tasks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tasks"));
                            }
                            tasks__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListImageTasksResponse {
                    tasks: tasks__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListImageTasksResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListImagesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.images.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListImagesResponse", len)?;
        if !self.images.is_empty() {
            struct_ser.serialize_field("images", &self.images)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListImagesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "images",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Images,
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
                            "images" => Ok(GeneratedField::Images),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListImagesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListImagesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListImagesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut images__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Images => {
                            if images__.is_some() {
                                return Err(serde::de::Error::duplicate_field("images"));
                            }
                            images__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListImagesResponse {
                    images: images__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListImagesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListPeersResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.self_.is_empty() {
            len += 1;
        }
        if self.allow_write {
            len += 1;
        }
        if !self.peers.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListPeersResponse", len)?;
        if !self.self_.is_empty() {
            struct_ser.serialize_field("self", &self.self_)?;
        }
        if self.allow_write {
            struct_ser.serialize_field("allow_write", &self.allow_write)?;
        }
        if !self.peers.is_empty() {
            struct_ser.serialize_field("peers", &self.peers)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListPeersResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "self",
            "allow_write",
            "allowWrite",
            "peers",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Self_,
            AllowWrite,
            Peers,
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
                            "self" => Ok(GeneratedField::Self_),
                            "allowWrite" | "allow_write" => Ok(GeneratedField::AllowWrite),
                            "peers" => Ok(GeneratedField::Peers),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListPeersResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListPeersResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListPeersResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut self___ = None;
                let mut allow_write__ = None;
                let mut peers__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Self_ => {
                            if self___.is_some() {
                                return Err(serde::de::Error::duplicate_field("self"));
                            }
                            self___ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllowWrite => {
                            if allow_write__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowWrite"));
                            }
                            allow_write__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Peers => {
                            if peers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("peers"));
                            }
                            peers__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListPeersResponse {
                    self_: self___.unwrap_or_default(),
                    allow_write: allow_write__.unwrap_or_default(),
                    peers: peers__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListPeersResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListProvisioningTemplatesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.templates.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListProvisioningTemplatesResponse", len)?;
        if !self.templates.is_empty() {
            struct_ser.serialize_field("templates", &self.templates)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListProvisioningTemplatesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "templates",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Templates,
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
                            "templates" => Ok(GeneratedField::Templates),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListProvisioningTemplatesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListProvisioningTemplatesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListProvisioningTemplatesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut templates__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Templates => {
                            if templates__.is_some() {
                                return Err(serde::de::Error::duplicate_field("templates"));
                            }
                            templates__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListProvisioningTemplatesResponse {
                    templates: templates__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListProvisioningTemplatesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListVirtualNetworksResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.networks.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListVirtualNetworksResponse", len)?;
        if !self.networks.is_empty() {
            struct_ser.serialize_field("networks", &self.networks)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListVirtualNetworksResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "networks",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Networks,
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
                            "networks" => Ok(GeneratedField::Networks),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListVirtualNetworksResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListVirtualNetworksResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListVirtualNetworksResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut networks__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Networks => {
                            if networks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("networks"));
                            }
                            networks__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListVirtualNetworksResponse {
                    networks: networks__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListVirtualNetworksResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListVmSnapshotsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.snapshots.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ListVmSnapshotsResponse", len)?;
        if !self.snapshots.is_empty() {
            struct_ser.serialize_field("snapshots", &self.snapshots)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListVmSnapshotsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshots",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Snapshots,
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
                            "snapshots" => Ok(GeneratedField::Snapshots),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListVmSnapshotsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ListVmSnapshotsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListVmSnapshotsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshots__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Snapshots => {
                            if snapshots__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshots"));
                            }
                            snapshots__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListVmSnapshotsResponse {
                    snapshots: snapshots__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ListVmSnapshotsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MigrateVmRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.target_node.is_empty() {
            len += 1;
        }
        if !self.target_url.is_empty() {
            len += 1;
        }
        if self.start.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.MigrateVmRequest", len)?;
        if !self.target_node.is_empty() {
            struct_ser.serialize_field("target_node", &self.target_node)?;
        }
        if !self.target_url.is_empty() {
            struct_ser.serialize_field("target_url", &self.target_url)?;
        }
        if let Some(v) = self.start.as_ref() {
            struct_ser.serialize_field("start", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MigrateVmRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "target_node",
            "targetNode",
            "target_url",
            "targetUrl",
            "start",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            TargetNode,
            TargetUrl,
            Start,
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
                            "targetNode" | "target_node" => Ok(GeneratedField::TargetNode),
                            "targetUrl" | "target_url" => Ok(GeneratedField::TargetUrl),
                            "start" => Ok(GeneratedField::Start),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MigrateVmRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.MigrateVmRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MigrateVmRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut target_node__ = None;
                let mut target_url__ = None;
                let mut start__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::TargetNode => {
                            if target_node__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetNode"));
                            }
                            target_node__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetUrl => {
                            if target_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetUrl"));
                            }
                            target_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Start => {
                            if start__.is_some() {
                                return Err(serde::de::Error::duplicate_field("start"));
                            }
                            start__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MigrateVmRequest {
                    target_node: target_node__.unwrap_or_default(),
                    target_url: target_url__.unwrap_or_default(),
                    start: start__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.MigrateVmRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MigratedWorkload {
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
        if !self.from_node.is_empty() {
            len += 1;
        }
        if !self.to_node.is_empty() {
            len += 1;
        }
        if self.was_running {
            len += 1;
        }
        if !self.new_id.is_empty() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if !self.cleanup_error.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.MigratedWorkload", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.from_node.is_empty() {
            struct_ser.serialize_field("from_node", &self.from_node)?;
        }
        if !self.to_node.is_empty() {
            struct_ser.serialize_field("to_node", &self.to_node)?;
        }
        if self.was_running {
            struct_ser.serialize_field("was_running", &self.was_running)?;
        }
        if !self.new_id.is_empty() {
            struct_ser.serialize_field("new_id", &self.new_id)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if !self.cleanup_error.is_empty() {
            struct_ser.serialize_field("cleanup_error", &self.cleanup_error)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MigratedWorkload {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "from_node",
            "fromNode",
            "to_node",
            "toNode",
            "was_running",
            "wasRunning",
            "new_id",
            "newId",
            "error",
            "cleanup_error",
            "cleanupError",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            FromNode,
            ToNode,
            WasRunning,
            NewId,
            Error,
            CleanupError,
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
                            "fromNode" | "from_node" => Ok(GeneratedField::FromNode),
                            "toNode" | "to_node" => Ok(GeneratedField::ToNode),
                            "wasRunning" | "was_running" => Ok(GeneratedField::WasRunning),
                            "newId" | "new_id" => Ok(GeneratedField::NewId),
                            "error" => Ok(GeneratedField::Error),
                            "cleanupError" | "cleanup_error" => Ok(GeneratedField::CleanupError),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MigratedWorkload;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.MigratedWorkload")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MigratedWorkload, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut from_node__ = None;
                let mut to_node__ = None;
                let mut was_running__ = None;
                let mut new_id__ = None;
                let mut error__ = None;
                let mut cleanup_error__ = None;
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
                        GeneratedField::FromNode => {
                            if from_node__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fromNode"));
                            }
                            from_node__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToNode => {
                            if to_node__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toNode"));
                            }
                            to_node__ = Some(map_.next_value()?);
                        }
                        GeneratedField::WasRunning => {
                            if was_running__.is_some() {
                                return Err(serde::de::Error::duplicate_field("wasRunning"));
                            }
                            was_running__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NewId => {
                            if new_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("newId"));
                            }
                            new_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CleanupError => {
                            if cleanup_error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cleanupError"));
                            }
                            cleanup_error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MigratedWorkload {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    from_node: from_node__.unwrap_or_default(),
                    to_node: to_node__.unwrap_or_default(),
                    was_running: was_running__.unwrap_or_default(),
                    new_id: new_id__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    cleanup_error: cleanup_error__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.MigratedWorkload", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for NodeImage {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if self.size_bytes != 0 {
            len += 1;
        }
        if !self.created_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.NodeImage", len)?;
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if self.size_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size_bytes", ToString::to_string(&self.size_bytes).as_str())?;
        }
        if !self.created_at.is_empty() {
            struct_ser.serialize_field("created_at", &self.created_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for NodeImage {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ref",
            "id",
            "size_bytes",
            "sizeBytes",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Ref,
            Id,
            SizeBytes,
            CreatedAt,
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
                            "ref" => Ok(GeneratedField::Ref),
                            "id" => Ok(GeneratedField::Id),
                            "sizeBytes" | "size_bytes" => Ok(GeneratedField::SizeBytes),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = NodeImage;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.NodeImage")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<NodeImage, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#ref__ = None;
                let mut id__ = None;
                let mut size_bytes__ = None;
                let mut created_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SizeBytes => {
                            if size_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sizeBytes"));
                            }
                            size_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(NodeImage {
                    r#ref: r#ref__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    size_bytes: size_bytes__.unwrap_or_default(),
                    created_at: created_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.NodeImage", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for NodeMemoryClaims {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.capacity_gib != 0. {
            len += 1;
        }
        if self.reserved_gib != 0. {
            len += 1;
        }
        if self.usable_gib != 0. {
            len += 1;
        }
        if !self.main.is_empty() {
            len += 1;
        }
        if self.main_gib != 0. {
            len += 1;
        }
        if self.builds != 0 {
            len += 1;
        }
        if self.builds_gib != 0. {
            len += 1;
        }
        if self.kept_gib != 0. {
            len += 1;
        }
        if self.workspaces != 0 {
            len += 1;
        }
        if self.free_gib != 0. {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.NodeMemoryClaims", len)?;
        if self.capacity_gib != 0. {
            struct_ser.serialize_field("capacity_gib", &self.capacity_gib)?;
        }
        if self.reserved_gib != 0. {
            struct_ser.serialize_field("reserved_gib", &self.reserved_gib)?;
        }
        if self.usable_gib != 0. {
            struct_ser.serialize_field("usable_gib", &self.usable_gib)?;
        }
        if !self.main.is_empty() {
            struct_ser.serialize_field("main", &self.main)?;
        }
        if self.main_gib != 0. {
            struct_ser.serialize_field("main_gib", &self.main_gib)?;
        }
        if self.builds != 0 {
            struct_ser.serialize_field("builds", &self.builds)?;
        }
        if self.builds_gib != 0. {
            struct_ser.serialize_field("builds_gib", &self.builds_gib)?;
        }
        if self.kept_gib != 0. {
            struct_ser.serialize_field("kept_gib", &self.kept_gib)?;
        }
        if self.workspaces != 0 {
            struct_ser.serialize_field("workspaces", &self.workspaces)?;
        }
        if self.free_gib != 0. {
            struct_ser.serialize_field("free_gib", &self.free_gib)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for NodeMemoryClaims {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "capacity_gib",
            "capacityGib",
            "reserved_gib",
            "reservedGib",
            "usable_gib",
            "usableGib",
            "main",
            "main_gib",
            "mainGib",
            "builds",
            "builds_gib",
            "buildsGib",
            "kept_gib",
            "keptGib",
            "workspaces",
            "free_gib",
            "freeGib",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CapacityGib,
            ReservedGib,
            UsableGib,
            Main,
            MainGib,
            Builds,
            BuildsGib,
            KeptGib,
            Workspaces,
            FreeGib,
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
                            "capacityGib" | "capacity_gib" => Ok(GeneratedField::CapacityGib),
                            "reservedGib" | "reserved_gib" => Ok(GeneratedField::ReservedGib),
                            "usableGib" | "usable_gib" => Ok(GeneratedField::UsableGib),
                            "main" => Ok(GeneratedField::Main),
                            "mainGib" | "main_gib" => Ok(GeneratedField::MainGib),
                            "builds" => Ok(GeneratedField::Builds),
                            "buildsGib" | "builds_gib" => Ok(GeneratedField::BuildsGib),
                            "keptGib" | "kept_gib" => Ok(GeneratedField::KeptGib),
                            "workspaces" => Ok(GeneratedField::Workspaces),
                            "freeGib" | "free_gib" => Ok(GeneratedField::FreeGib),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = NodeMemoryClaims;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.NodeMemoryClaims")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<NodeMemoryClaims, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut capacity_gib__ = None;
                let mut reserved_gib__ = None;
                let mut usable_gib__ = None;
                let mut main__ = None;
                let mut main_gib__ = None;
                let mut builds__ = None;
                let mut builds_gib__ = None;
                let mut kept_gib__ = None;
                let mut workspaces__ = None;
                let mut free_gib__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CapacityGib => {
                            if capacity_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("capacityGib"));
                            }
                            capacity_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ReservedGib => {
                            if reserved_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reservedGib"));
                            }
                            reserved_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::UsableGib => {
                            if usable_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("usableGib"));
                            }
                            usable_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Main => {
                            if main__.is_some() {
                                return Err(serde::de::Error::duplicate_field("main"));
                            }
                            main__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MainGib => {
                            if main_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mainGib"));
                            }
                            main_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Builds => {
                            if builds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("builds"));
                            }
                            builds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::BuildsGib => {
                            if builds_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("buildsGib"));
                            }
                            builds_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::KeptGib => {
                            if kept_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keptGib"));
                            }
                            kept_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Workspaces => {
                            if workspaces__.is_some() {
                                return Err(serde::de::Error::duplicate_field("workspaces"));
                            }
                            workspaces__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::FreeGib => {
                            if free_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("freeGib"));
                            }
                            free_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(NodeMemoryClaims {
                    capacity_gib: capacity_gib__.unwrap_or_default(),
                    reserved_gib: reserved_gib__.unwrap_or_default(),
                    usable_gib: usable_gib__.unwrap_or_default(),
                    main: main__.unwrap_or_default(),
                    main_gib: main_gib__.unwrap_or_default(),
                    builds: builds__.unwrap_or_default(),
                    builds_gib: builds_gib__.unwrap_or_default(),
                    kept_gib: kept_gib__.unwrap_or_default(),
                    workspaces: workspaces__.unwrap_or_default(),
                    free_gib: free_gib__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.NodeMemoryClaims", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for NodePeer {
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
        if self.default {
            len += 1;
        }
        if self.head {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if !self.health.is_empty() {
            len += 1;
        }
        if !self.machine.is_empty() {
            len += 1;
        }
        if !self.queue.is_empty() {
            len += 1;
        }
        if !self.version.is_empty() {
            len += 1;
        }
        if !self.job.is_empty() {
            len += 1;
        }
        if self.pending != 0 {
            len += 1;
        }
        if !self.reserved_for.is_empty() {
            len += 1;
        }
        if self.builds != 0 {
            len += 1;
        }
        if self.memory.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.NodePeer", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.default {
            struct_ser.serialize_field("default", &self.default)?;
        }
        if self.head {
            struct_ser.serialize_field("head", &self.head)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if !self.health.is_empty() {
            struct_ser.serialize_field("health", &self.health)?;
        }
        if !self.machine.is_empty() {
            struct_ser.serialize_field("machine", &self.machine)?;
        }
        if !self.queue.is_empty() {
            struct_ser.serialize_field("queue", &self.queue)?;
        }
        if !self.version.is_empty() {
            struct_ser.serialize_field("version", &self.version)?;
        }
        if !self.job.is_empty() {
            struct_ser.serialize_field("job", &self.job)?;
        }
        if self.pending != 0 {
            struct_ser.serialize_field("pending", &self.pending)?;
        }
        if !self.reserved_for.is_empty() {
            struct_ser.serialize_field("reserved_for", &self.reserved_for)?;
        }
        if self.builds != 0 {
            struct_ser.serialize_field("builds", &self.builds)?;
        }
        if let Some(v) = self.memory.as_ref() {
            struct_ser.serialize_field("memory", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for NodePeer {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "default",
            "head",
            "labels",
            "health",
            "machine",
            "queue",
            "version",
            "job",
            "pending",
            "reserved_for",
            "reservedFor",
            "builds",
            "memory",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Default,
            Head,
            Labels,
            Health,
            Machine,
            Queue,
            Version,
            Job,
            Pending,
            ReservedFor,
            Builds,
            Memory,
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
                            "default" => Ok(GeneratedField::Default),
                            "head" => Ok(GeneratedField::Head),
                            "labels" => Ok(GeneratedField::Labels),
                            "health" => Ok(GeneratedField::Health),
                            "machine" => Ok(GeneratedField::Machine),
                            "queue" => Ok(GeneratedField::Queue),
                            "version" => Ok(GeneratedField::Version),
                            "job" => Ok(GeneratedField::Job),
                            "pending" => Ok(GeneratedField::Pending),
                            "reservedFor" | "reserved_for" => Ok(GeneratedField::ReservedFor),
                            "builds" => Ok(GeneratedField::Builds),
                            "memory" => Ok(GeneratedField::Memory),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = NodePeer;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.NodePeer")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<NodePeer, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut default__ = None;
                let mut head__ = None;
                let mut labels__ = None;
                let mut health__ = None;
                let mut machine__ = None;
                let mut queue__ = None;
                let mut version__ = None;
                let mut job__ = None;
                let mut pending__ = None;
                let mut reserved_for__ = None;
                let mut builds__ = None;
                let mut memory__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Default => {
                            if default__.is_some() {
                                return Err(serde::de::Error::duplicate_field("default"));
                            }
                            default__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Head => {
                            if head__.is_some() {
                                return Err(serde::de::Error::duplicate_field("head"));
                            }
                            head__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Health => {
                            if health__.is_some() {
                                return Err(serde::de::Error::duplicate_field("health"));
                            }
                            health__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Machine => {
                            if machine__.is_some() {
                                return Err(serde::de::Error::duplicate_field("machine"));
                            }
                            machine__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Queue => {
                            if queue__.is_some() {
                                return Err(serde::de::Error::duplicate_field("queue"));
                            }
                            queue__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Version => {
                            if version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("version"));
                            }
                            version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Job => {
                            if job__.is_some() {
                                return Err(serde::de::Error::duplicate_field("job"));
                            }
                            job__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Pending => {
                            if pending__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pending"));
                            }
                            pending__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ReservedFor => {
                            if reserved_for__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reservedFor"));
                            }
                            reserved_for__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Builds => {
                            if builds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("builds"));
                            }
                            builds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Memory => {
                            if memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memory"));
                            }
                            memory__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(NodePeer {
                    name: name__.unwrap_or_default(),
                    default: default__.unwrap_or_default(),
                    head: head__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    health: health__.unwrap_or_default(),
                    machine: machine__.unwrap_or_default(),
                    queue: queue__.unwrap_or_default(),
                    version: version__.unwrap_or_default(),
                    job: job__.unwrap_or_default(),
                    pending: pending__.unwrap_or_default(),
                    reserved_for: reserved_for__.unwrap_or_default(),
                    builds: builds__.unwrap_or_default(),
                    memory: memory__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.NodePeer", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for OciArtifactFile {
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
        if !self.media_type.is_empty() {
            len += 1;
        }
        if self.size != 0 {
            len += 1;
        }
        if !self.data_base64.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.OciArtifactFile", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.media_type.is_empty() {
            struct_ser.serialize_field("media_type", &self.media_type)?;
        }
        if self.size != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size", ToString::to_string(&self.size).as_str())?;
        }
        if !self.data_base64.is_empty() {
            struct_ser.serialize_field("data_base64", &self.data_base64)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for OciArtifactFile {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "media_type",
            "mediaType",
            "size",
            "data_base64",
            "dataBase64",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            MediaType,
            Size,
            DataBase64,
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
                            "mediaType" | "media_type" => Ok(GeneratedField::MediaType),
                            "size" => Ok(GeneratedField::Size),
                            "dataBase64" | "data_base64" => Ok(GeneratedField::DataBase64),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = OciArtifactFile;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.OciArtifactFile")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<OciArtifactFile, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut media_type__ = None;
                let mut size__ = None;
                let mut data_base64__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MediaType => {
                            if media_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mediaType"));
                            }
                            media_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Size => {
                            if size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("size"));
                            }
                            size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::DataBase64 => {
                            if data_base64__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dataBase64"));
                            }
                            data_base64__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(OciArtifactFile {
                    name: name__.unwrap_or_default(),
                    media_type: media_type__.unwrap_or_default(),
                    size: size__.unwrap_or_default(),
                    data_base64: data_base64__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.OciArtifactFile", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for OciArtifactUpload {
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
        if !self.media_type.is_empty() {
            len += 1;
        }
        if !self.data_base64.is_empty() {
            len += 1;
        }
        if !self.data.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.OciArtifactUpload", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.media_type.is_empty() {
            struct_ser.serialize_field("media_type", &self.media_type)?;
        }
        if !self.data_base64.is_empty() {
            struct_ser.serialize_field("data_base64", &self.data_base64)?;
        }
        if !self.data.is_empty() {
            struct_ser.serialize_field("data", &self.data)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for OciArtifactUpload {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "media_type",
            "mediaType",
            "data_base64",
            "dataBase64",
            "data",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            MediaType,
            DataBase64,
            Data,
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
                            "mediaType" | "media_type" => Ok(GeneratedField::MediaType),
                            "dataBase64" | "data_base64" => Ok(GeneratedField::DataBase64),
                            "data" => Ok(GeneratedField::Data),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = OciArtifactUpload;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.OciArtifactUpload")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<OciArtifactUpload, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut media_type__ = None;
                let mut data_base64__ = None;
                let mut data__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MediaType => {
                            if media_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mediaType"));
                            }
                            media_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DataBase64 => {
                            if data_base64__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dataBase64"));
                            }
                            data_base64__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Data => {
                            if data__.is_some() {
                                return Err(serde::de::Error::duplicate_field("data"));
                            }
                            data__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(OciArtifactUpload {
                    name: name__.unwrap_or_default(),
                    media_type: media_type__.unwrap_or_default(),
                    data_base64: data_base64__.unwrap_or_default(),
                    data: data__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.OciArtifactUpload", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for PatchVmEnvRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.set.is_empty() {
            len += 1;
        }
        if !self.unset.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.PatchVmEnvRequest", len)?;
        if !self.set.is_empty() {
            struct_ser.serialize_field("set", &self.set)?;
        }
        if !self.unset.is_empty() {
            struct_ser.serialize_field("unset", &self.unset)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PatchVmEnvRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "set",
            "unset",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Set,
            Unset,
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
                            "set" => Ok(GeneratedField::Set),
                            "unset" => Ok(GeneratedField::Unset),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PatchVmEnvRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.PatchVmEnvRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PatchVmEnvRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut set__ = None;
                let mut unset__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Set => {
                            if set__.is_some() {
                                return Err(serde::de::Error::duplicate_field("set"));
                            }
                            set__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Unset => {
                            if unset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unset"));
                            }
                            unset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PatchVmEnvRequest {
                    set: set__.unwrap_or_default(),
                    unset: unset__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.PatchVmEnvRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PatchVmSharesRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.add.is_empty() {
            len += 1;
        }
        if !self.remove.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.PatchVmSharesRequest", len)?;
        if !self.add.is_empty() {
            struct_ser.serialize_field("add", &self.add)?;
        }
        if !self.remove.is_empty() {
            struct_ser.serialize_field("remove", &self.remove)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PatchVmSharesRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "add",
            "remove",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Add,
            Remove,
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
                            "add" => Ok(GeneratedField::Add),
                            "remove" => Ok(GeneratedField::Remove),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PatchVmSharesRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.PatchVmSharesRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PatchVmSharesRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut add__ = None;
                let mut remove__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Add => {
                            if add__.is_some() {
                                return Err(serde::de::Error::duplicate_field("add"));
                            }
                            add__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Remove => {
                            if remove__.is_some() {
                                return Err(serde::de::Error::duplicate_field("remove"));
                            }
                            remove__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PatchVmSharesRequest {
                    add: add__.unwrap_or_default(),
                    remove: remove__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.PatchVmSharesRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisioningTemplate {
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
        if !self.distro.is_empty() {
            len += 1;
        }
        if !self.script.is_empty() {
            len += 1;
        }
        if !self.created_at.is_empty() {
            len += 1;
        }
        if !self.updated_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ProvisioningTemplate", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.distro.is_empty() {
            struct_ser.serialize_field("distro", &self.distro)?;
        }
        if !self.script.is_empty() {
            struct_ser.serialize_field("script", &self.script)?;
        }
        if !self.created_at.is_empty() {
            struct_ser.serialize_field("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_empty() {
            struct_ser.serialize_field("updated_at", &self.updated_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProvisioningTemplate {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "distro",
            "script",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            Distro,
            Script,
            CreatedAt,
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
                            "id" => Ok(GeneratedField::Id),
                            "name" => Ok(GeneratedField::Name),
                            "distro" => Ok(GeneratedField::Distro),
                            "script" => Ok(GeneratedField::Script),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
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
            type Value = ProvisioningTemplate;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ProvisioningTemplate")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisioningTemplate, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut distro__ = None;
                let mut script__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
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
                        GeneratedField::Distro => {
                            if distro__.is_some() {
                                return Err(serde::de::Error::duplicate_field("distro"));
                            }
                            distro__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Script => {
                            if script__.is_some() {
                                return Err(serde::de::Error::duplicate_field("script"));
                            }
                            script__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProvisioningTemplate {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    distro: distro__.unwrap_or_default(),
                    script: script__.unwrap_or_default(),
                    created_at: created_at__.unwrap_or_default(),
                    updated_at: updated_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ProvisioningTemplate", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullImageRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if self.r#async {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.PullImageRequest", len)?;
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if self.r#async {
            struct_ser.serialize_field("async", &self.r#async)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullImageRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ref",
            "async",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Ref,
            Async,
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
                            "ref" => Ok(GeneratedField::Ref),
                            "async" => Ok(GeneratedField::Async),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PullImageRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.PullImageRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullImageRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#ref__ = None;
                let mut r#async__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Async => {
                            if r#async__.is_some() {
                                return Err(serde::de::Error::duplicate_field("async"));
                            }
                            r#async__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullImageRequest {
                    r#ref: r#ref__.unwrap_or_default(),
                    r#async: r#async__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.PullImageRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullOciArtifactRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.repo.is_empty() {
            len += 1;
        }
        if !self.r#ref.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.PullOciArtifactRequest", len)?;
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullOciArtifactRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "repo",
            "ref",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Repo,
            Ref,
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
                            "repo" => Ok(GeneratedField::Repo),
                            "ref" => Ok(GeneratedField::Ref),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PullOciArtifactRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.PullOciArtifactRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullOciArtifactRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut repo__ = None;
                let mut r#ref__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullOciArtifactRequest {
                    repo: repo__.unwrap_or_default(),
                    r#ref: r#ref__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.PullOciArtifactRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullOciArtifactResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.files.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.PullOciArtifactResponse", len)?;
        if !self.files.is_empty() {
            struct_ser.serialize_field("files", &self.files)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullOciArtifactResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "files",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Files,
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
                            "files" => Ok(GeneratedField::Files),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PullOciArtifactResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.PullOciArtifactResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullOciArtifactResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut files__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Files => {
                            if files__.is_some() {
                                return Err(serde::de::Error::duplicate_field("files"));
                            }
                            files__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullOciArtifactResponse {
                    files: files__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.PullOciArtifactResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PushOciArtifactRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.repo.is_empty() {
            len += 1;
        }
        if !self.tag.is_empty() {
            len += 1;
        }
        if !self.files.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.PushOciArtifactRequest", len)?;
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if !self.tag.is_empty() {
            struct_ser.serialize_field("tag", &self.tag)?;
        }
        if !self.files.is_empty() {
            struct_ser.serialize_field("files", &self.files)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PushOciArtifactRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "repo",
            "tag",
            "files",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Repo,
            Tag,
            Files,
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
                            "repo" => Ok(GeneratedField::Repo),
                            "tag" => Ok(GeneratedField::Tag),
                            "files" => Ok(GeneratedField::Files),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PushOciArtifactRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.PushOciArtifactRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PushOciArtifactRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut repo__ = None;
                let mut tag__ = None;
                let mut files__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tag => {
                            if tag__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tag"));
                            }
                            tag__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Files => {
                            if files__.is_some() {
                                return Err(serde::de::Error::duplicate_field("files"));
                            }
                            files__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PushOciArtifactRequest {
                    repo: repo__.unwrap_or_default(),
                    tag: tag__.unwrap_or_default(),
                    files: files__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.PushOciArtifactRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PushOciArtifactResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.digest.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.PushOciArtifactResponse", len)?;
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PushOciArtifactResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "digest",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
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
            type Value = PushOciArtifactResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.PushOciArtifactResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PushOciArtifactResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut digest__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                Ok(PushOciArtifactResponse {
                    digest: digest__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.PushOciArtifactResponse", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for RemoteDevice {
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
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.serial.is_empty() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.connected_at.is_empty() {
            len += 1;
        }
        if self.lease.is_some() {
            len += 1;
        }
        if self.busy {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.RemoteDevice", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.serial.is_empty() {
            struct_ser.serialize_field("serial", &self.serial)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.connected_at.is_empty() {
            struct_ser.serialize_field("connected_at", &self.connected_at)?;
        }
        if let Some(v) = self.lease.as_ref() {
            struct_ser.serialize_field("lease", v)?;
        }
        if self.busy {
            struct_ser.serialize_field("busy", &self.busy)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RemoteDevice {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "kind",
            "serial",
            "label",
            "owner",
            "connected_at",
            "connectedAt",
            "lease",
            "busy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Kind,
            Serial,
            Label,
            Owner,
            ConnectedAt,
            Lease,
            Busy,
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
                            "kind" => Ok(GeneratedField::Kind),
                            "serial" => Ok(GeneratedField::Serial),
                            "label" => Ok(GeneratedField::Label),
                            "owner" => Ok(GeneratedField::Owner),
                            "connectedAt" | "connected_at" => Ok(GeneratedField::ConnectedAt),
                            "lease" => Ok(GeneratedField::Lease),
                            "busy" => Ok(GeneratedField::Busy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RemoteDevice;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.RemoteDevice")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RemoteDevice, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut kind__ = None;
                let mut serial__ = None;
                let mut label__ = None;
                let mut owner__ = None;
                let mut connected_at__ = None;
                let mut lease__ = None;
                let mut busy__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Serial => {
                            if serial__.is_some() {
                                return Err(serde::de::Error::duplicate_field("serial"));
                            }
                            serial__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ConnectedAt => {
                            if connected_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("connectedAt"));
                            }
                            connected_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Lease => {
                            if lease__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lease"));
                            }
                            lease__ = map_.next_value()?;
                        }
                        GeneratedField::Busy => {
                            if busy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("busy"));
                            }
                            busy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RemoteDevice {
                    id: id__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    serial: serial__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    connected_at: connected_at__.unwrap_or_default(),
                    lease: lease__,
                    busy: busy__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.RemoteDevice", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RemoteDeviceLease {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.lease_id.is_empty() {
            len += 1;
        }
        if !self.device_id.is_empty() {
            len += 1;
        }
        if !self.lessee.is_empty() {
            len += 1;
        }
        if !self.vm_id.is_empty() {
            len += 1;
        }
        if !self.job_id.is_empty() {
            len += 1;
        }
        if !self.leased_at.is_empty() {
            len += 1;
        }
        if !self.expires_at.is_empty() {
            len += 1;
        }
        if !self.endpoint.is_empty() {
            len += 1;
        }
        if !self.lent_by.is_empty() {
            len += 1;
        }
        if self.last_stream_close.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.RemoteDeviceLease", len)?;
        if !self.lease_id.is_empty() {
            struct_ser.serialize_field("lease_id", &self.lease_id)?;
        }
        if !self.device_id.is_empty() {
            struct_ser.serialize_field("device_id", &self.device_id)?;
        }
        if !self.lessee.is_empty() {
            struct_ser.serialize_field("lessee", &self.lessee)?;
        }
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if !self.leased_at.is_empty() {
            struct_ser.serialize_field("leased_at", &self.leased_at)?;
        }
        if !self.expires_at.is_empty() {
            struct_ser.serialize_field("expires_at", &self.expires_at)?;
        }
        if !self.endpoint.is_empty() {
            struct_ser.serialize_field("endpoint", &self.endpoint)?;
        }
        if !self.lent_by.is_empty() {
            struct_ser.serialize_field("lent_by", &self.lent_by)?;
        }
        if let Some(v) = self.last_stream_close.as_ref() {
            struct_ser.serialize_field("last_stream_close", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RemoteDeviceLease {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "lease_id",
            "leaseId",
            "device_id",
            "deviceId",
            "lessee",
            "vm_id",
            "vmId",
            "job_id",
            "jobId",
            "leased_at",
            "leasedAt",
            "expires_at",
            "expiresAt",
            "endpoint",
            "lent_by",
            "lentBy",
            "last_stream_close",
            "lastStreamClose",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            LeaseId,
            DeviceId,
            Lessee,
            VmId,
            JobId,
            LeasedAt,
            ExpiresAt,
            Endpoint,
            LentBy,
            LastStreamClose,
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
                            "leaseId" | "lease_id" => Ok(GeneratedField::LeaseId),
                            "deviceId" | "device_id" => Ok(GeneratedField::DeviceId),
                            "lessee" => Ok(GeneratedField::Lessee),
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "leasedAt" | "leased_at" => Ok(GeneratedField::LeasedAt),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "endpoint" => Ok(GeneratedField::Endpoint),
                            "lentBy" | "lent_by" => Ok(GeneratedField::LentBy),
                            "lastStreamClose" | "last_stream_close" => Ok(GeneratedField::LastStreamClose),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RemoteDeviceLease;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.RemoteDeviceLease")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RemoteDeviceLease, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut lease_id__ = None;
                let mut device_id__ = None;
                let mut lessee__ = None;
                let mut vm_id__ = None;
                let mut job_id__ = None;
                let mut leased_at__ = None;
                let mut expires_at__ = None;
                let mut endpoint__ = None;
                let mut lent_by__ = None;
                let mut last_stream_close__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::LeaseId => {
                            if lease_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leaseId"));
                            }
                            lease_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DeviceId => {
                            if device_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deviceId"));
                            }
                            device_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Lessee => {
                            if lessee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lessee"));
                            }
                            lessee__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeasedAt => {
                            if leased_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leasedAt"));
                            }
                            leased_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Endpoint => {
                            if endpoint__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endpoint"));
                            }
                            endpoint__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LentBy => {
                            if lent_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lentBy"));
                            }
                            lent_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastStreamClose => {
                            if last_stream_close__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastStreamClose"));
                            }
                            last_stream_close__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RemoteDeviceLease {
                    lease_id: lease_id__.unwrap_or_default(),
                    device_id: device_id__.unwrap_or_default(),
                    lessee: lessee__.unwrap_or_default(),
                    vm_id: vm_id__.unwrap_or_default(),
                    job_id: job_id__.unwrap_or_default(),
                    leased_at: leased_at__.unwrap_or_default(),
                    expires_at: expires_at__.unwrap_or_default(),
                    endpoint: endpoint__.unwrap_or_default(),
                    lent_by: lent_by__.unwrap_or_default(),
                    last_stream_close: last_stream_close__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.RemoteDeviceLease", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RemoteDeviceList {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.devices.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.RemoteDeviceList", len)?;
        if !self.devices.is_empty() {
            struct_ser.serialize_field("devices", &self.devices)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RemoteDeviceList {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "devices",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Devices,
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
                            "devices" => Ok(GeneratedField::Devices),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RemoteDeviceList;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.RemoteDeviceList")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RemoteDeviceList, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut devices__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Devices => {
                            if devices__.is_some() {
                                return Err(serde::de::Error::duplicate_field("devices"));
                            }
                            devices__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RemoteDeviceList {
                    devices: devices__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.RemoteDeviceList", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RemoteDeviceSelector {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.serial.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.RemoteDeviceSelector", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.serial.is_empty() {
            struct_ser.serialize_field("serial", &self.serial)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RemoteDeviceSelector {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "owner",
            "serial",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Owner,
            Serial,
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
                            "kind" => Ok(GeneratedField::Kind),
                            "owner" => Ok(GeneratedField::Owner),
                            "serial" => Ok(GeneratedField::Serial),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RemoteDeviceSelector;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.RemoteDeviceSelector")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RemoteDeviceSelector, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut owner__ = None;
                let mut serial__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Serial => {
                            if serial__.is_some() {
                                return Err(serde::de::Error::duplicate_field("serial"));
                            }
                            serial__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RemoteDeviceSelector {
                    kind: kind__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    serial: serial__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.RemoteDeviceSelector", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RemoteDeviceStreamClose {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.reason.is_empty() {
            len += 1;
        }
        if !self.side.is_empty() {
            len += 1;
        }
        if !self.closed_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.RemoteDeviceStreamClose", len)?;
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if !self.side.is_empty() {
            struct_ser.serialize_field("side", &self.side)?;
        }
        if !self.closed_at.is_empty() {
            struct_ser.serialize_field("closed_at", &self.closed_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RemoteDeviceStreamClose {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "reason",
            "side",
            "closed_at",
            "closedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Reason,
            Side,
            ClosedAt,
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
                            "reason" => Ok(GeneratedField::Reason),
                            "side" => Ok(GeneratedField::Side),
                            "closedAt" | "closed_at" => Ok(GeneratedField::ClosedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RemoteDeviceStreamClose;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.RemoteDeviceStreamClose")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RemoteDeviceStreamClose, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut reason__ = None;
                let mut side__ = None;
                let mut closed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Side => {
                            if side__.is_some() {
                                return Err(serde::de::Error::duplicate_field("side"));
                            }
                            side__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ClosedAt => {
                            if closed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("closedAt"));
                            }
                            closed_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RemoteDeviceStreamClose {
                    reason: reason__.unwrap_or_default(),
                    side: side__.unwrap_or_default(),
                    closed_at: closed_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.RemoteDeviceStreamClose", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReplaceVmEnvRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.env.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ReplaceVmEnvRequest", len)?;
        if let Some(v) = self.env.as_ref() {
            struct_ser.serialize_field("env", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReplaceVmEnvRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "env",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Env,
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
                            "env" => Ok(GeneratedField::Env),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReplaceVmEnvRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ReplaceVmEnvRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReplaceVmEnvRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut env__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Env => {
                            if env__.is_some() {
                                return Err(serde::de::Error::duplicate_field("env"));
                            }
                            env__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReplaceVmEnvRequest {
                    env: env__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ReplaceVmEnvRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReplaceVmSharesRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.shares.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ReplaceVmSharesRequest", len)?;
        if let Some(v) = self.shares.as_ref() {
            struct_ser.serialize_field("shares", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReplaceVmSharesRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "shares",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Shares,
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
                            "shares" => Ok(GeneratedField::Shares),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReplaceVmSharesRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ReplaceVmSharesRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReplaceVmSharesRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut shares__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Shares => {
                            if shares__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shares"));
                            }
                            shares__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReplaceVmSharesRequest {
                    shares: shares__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ReplaceVmSharesRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReplaceVmTagsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.tags.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ReplaceVmTagsRequest", len)?;
        if let Some(v) = self.tags.as_ref() {
            struct_ser.serialize_field("tags", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReplaceVmTagsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "tags",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Tags,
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
                            "tags" => Ok(GeneratedField::Tags),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReplaceVmTagsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ReplaceVmTagsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReplaceVmTagsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut tags__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReplaceVmTagsRequest {
                    tags: tags__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ReplaceVmTagsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReplayWebhookResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.webhook.is_empty() {
            len += 1;
        }
        if self.queued != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.ReplayWebhookResponse", len)?;
        if !self.webhook.is_empty() {
            struct_ser.serialize_field("webhook", &self.webhook)?;
        }
        if self.queued != 0 {
            struct_ser.serialize_field("queued", &self.queued)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReplayWebhookResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "webhook",
            "queued",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Webhook,
            Queued,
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
                            "webhook" => Ok(GeneratedField::Webhook),
                            "queued" => Ok(GeneratedField::Queued),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReplayWebhookResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.ReplayWebhookResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReplayWebhookResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut webhook__ = None;
                let mut queued__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Webhook => {
                            if webhook__.is_some() {
                                return Err(serde::de::Error::duplicate_field("webhook"));
                            }
                            webhook__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Queued => {
                            if queued__.is_some() {
                                return Err(serde::de::Error::duplicate_field("queued"));
                            }
                            queued__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReplayWebhookResponse {
                    webhook: webhook__.unwrap_or_default(),
                    queued: queued__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.ReplayWebhookResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RestoreDriveSnapshotRequest {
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
        if !self.mount_path.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.RestoreDriveSnapshotRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.mount_path.is_empty() {
            struct_ser.serialize_field("mount_path", &self.mount_path)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RestoreDriveSnapshotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "mount_path",
            "mountPath",
            "owner",
            "tags",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            MountPath,
            Owner,
            Tags,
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
                            "mountPath" | "mount_path" => Ok(GeneratedField::MountPath),
                            "owner" => Ok(GeneratedField::Owner),
                            "tags" => Ok(GeneratedField::Tags),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RestoreDriveSnapshotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.RestoreDriveSnapshotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RestoreDriveSnapshotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut mount_path__ = None;
                let mut owner__ = None;
                let mut tags__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MountPath => {
                            if mount_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mountPath"));
                            }
                            mount_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RestoreDriveSnapshotRequest {
                    name: name__.unwrap_or_default(),
                    mount_path: mount_path__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.RestoreDriveSnapshotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RollbackDriveSnapshotResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.drive.is_some() {
            len += 1;
        }
        if self.pre_rollback_snapshot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.RollbackDriveSnapshotResponse", len)?;
        if let Some(v) = self.drive.as_ref() {
            struct_ser.serialize_field("drive", v)?;
        }
        if let Some(v) = self.pre_rollback_snapshot.as_ref() {
            struct_ser.serialize_field("pre_rollback_snapshot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RollbackDriveSnapshotResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "drive",
            "pre_rollback_snapshot",
            "preRollbackSnapshot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Drive,
            PreRollbackSnapshot,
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
                            "drive" => Ok(GeneratedField::Drive),
                            "preRollbackSnapshot" | "pre_rollback_snapshot" => Ok(GeneratedField::PreRollbackSnapshot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RollbackDriveSnapshotResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.RollbackDriveSnapshotResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RollbackDriveSnapshotResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut drive__ = None;
                let mut pre_rollback_snapshot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Drive => {
                            if drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drive"));
                            }
                            drive__ = map_.next_value()?;
                        }
                        GeneratedField::PreRollbackSnapshot => {
                            if pre_rollback_snapshot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preRollbackSnapshot"));
                            }
                            pre_rollback_snapshot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RollbackDriveSnapshotResponse {
                    drive: drive__,
                    pre_rollback_snapshot: pre_rollback_snapshot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.RollbackDriveSnapshotResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetDriveOwnerRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SetDriveOwnerRequest", len)?;
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetDriveOwnerRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "owner",
            "tags",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Owner,
            Tags,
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
                            "owner" => Ok(GeneratedField::Owner),
                            "tags" => Ok(GeneratedField::Tags),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetDriveOwnerRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SetDriveOwnerRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetDriveOwnerRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut owner__ = None;
                let mut tags__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetDriveOwnerRequest {
                    owner: owner__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SetDriveOwnerRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetDrivePinHotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.pin_hot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SetDrivePinHotRequest", len)?;
        if let Some(v) = self.pin_hot.as_ref() {
            struct_ser.serialize_field("pin_hot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetDrivePinHotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "pin_hot",
            "pinHot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            PinHot,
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
                            "pinHot" | "pin_hot" => Ok(GeneratedField::PinHot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetDrivePinHotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SetDrivePinHotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetDrivePinHotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut pin_hot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::PinHot => {
                            if pin_hot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pinHot"));
                            }
                            pin_hot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetDrivePinHotRequest {
                    pin_hot: pin_hot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SetDrivePinHotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetDriveSnapshotSpaceRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.bytes.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SetDriveSnapshotSpaceRequest", len)?;
        if let Some(v) = self.bytes.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("bytes", ToString::to_string(&v).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetDriveSnapshotSpaceRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "bytes",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Bytes,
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
                            "bytes" => Ok(GeneratedField::Bytes),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetDriveSnapshotSpaceRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SetDriveSnapshotSpaceRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetDriveSnapshotSpaceRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut bytes__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Bytes => {
                            if bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bytes"));
                            }
                            bytes__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetDriveSnapshotSpaceRequest {
                    bytes: bytes__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SetDriveSnapshotSpaceRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetVirtualNetworkPolicyRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.isolation.is_empty() {
            len += 1;
        }
        if self.vpn_expose {
            len += 1;
        }
        if !self.firewall_rules.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SetVirtualNetworkPolicyRequest", len)?;
        if !self.isolation.is_empty() {
            struct_ser.serialize_field("isolation", &self.isolation)?;
        }
        if self.vpn_expose {
            struct_ser.serialize_field("vpn_expose", &self.vpn_expose)?;
        }
        if !self.firewall_rules.is_empty() {
            struct_ser.serialize_field("firewall_rules", &self.firewall_rules)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetVirtualNetworkPolicyRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "isolation",
            "vpn_expose",
            "vpnExpose",
            "firewall_rules",
            "firewallRules",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Isolation,
            VpnExpose,
            FirewallRules,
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
                            "isolation" => Ok(GeneratedField::Isolation),
                            "vpnExpose" | "vpn_expose" => Ok(GeneratedField::VpnExpose),
                            "firewallRules" | "firewall_rules" => Ok(GeneratedField::FirewallRules),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetVirtualNetworkPolicyRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SetVirtualNetworkPolicyRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetVirtualNetworkPolicyRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut isolation__ = None;
                let mut vpn_expose__ = None;
                let mut firewall_rules__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Isolation => {
                            if isolation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("isolation"));
                            }
                            isolation__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VpnExpose => {
                            if vpn_expose__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vpnExpose"));
                            }
                            vpn_expose__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FirewallRules => {
                            if firewall_rules__.is_some() {
                                return Err(serde::de::Error::duplicate_field("firewallRules"));
                            }
                            firewall_rules__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetVirtualNetworkPolicyRequest {
                    isolation: isolation__.unwrap_or_default(),
                    vpn_expose: vpn_expose__.unwrap_or_default(),
                    firewall_rules: firewall_rules__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SetVirtualNetworkPolicyRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetVmHealthCheckRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.http.is_some() {
            len += 1;
        }
        if !self.command.is_empty() {
            len += 1;
        }
        if !self.failure_exit_codes.is_empty() {
            len += 1;
        }
        if self.interval_sec != 0 {
            len += 1;
        }
        if self.timeout_sec != 0 {
            len += 1;
        }
        if self.start_period_sec != 0 {
            len += 1;
        }
        if self.failure_threshold != 0 {
            len += 1;
        }
        if self.timeout_threshold_sec != 0 {
            len += 1;
        }
        if self.max_restarts != 0 {
            len += 1;
        }
        if self.disabled {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SetVmHealthCheckRequest", len)?;
        if let Some(v) = self.http.as_ref() {
            struct_ser.serialize_field("http", v)?;
        }
        if !self.command.is_empty() {
            struct_ser.serialize_field("command", &self.command)?;
        }
        if !self.failure_exit_codes.is_empty() {
            struct_ser.serialize_field("failure_exit_codes", &self.failure_exit_codes)?;
        }
        if self.interval_sec != 0 {
            struct_ser.serialize_field("interval_sec", &self.interval_sec)?;
        }
        if self.timeout_sec != 0 {
            struct_ser.serialize_field("timeout_sec", &self.timeout_sec)?;
        }
        if self.start_period_sec != 0 {
            struct_ser.serialize_field("start_period_sec", &self.start_period_sec)?;
        }
        if self.failure_threshold != 0 {
            struct_ser.serialize_field("failure_threshold", &self.failure_threshold)?;
        }
        if self.timeout_threshold_sec != 0 {
            struct_ser.serialize_field("timeout_threshold_sec", &self.timeout_threshold_sec)?;
        }
        if self.max_restarts != 0 {
            struct_ser.serialize_field("max_restarts", &self.max_restarts)?;
        }
        if self.disabled {
            struct_ser.serialize_field("disabled", &self.disabled)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetVmHealthCheckRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "http",
            "command",
            "failure_exit_codes",
            "failureExitCodes",
            "interval_sec",
            "intervalSec",
            "timeout_sec",
            "timeoutSec",
            "start_period_sec",
            "startPeriodSec",
            "failure_threshold",
            "failureThreshold",
            "timeout_threshold_sec",
            "timeoutThresholdSec",
            "max_restarts",
            "maxRestarts",
            "disabled",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Http,
            Command,
            FailureExitCodes,
            IntervalSec,
            TimeoutSec,
            StartPeriodSec,
            FailureThreshold,
            TimeoutThresholdSec,
            MaxRestarts,
            Disabled,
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
                            "http" => Ok(GeneratedField::Http),
                            "command" => Ok(GeneratedField::Command),
                            "failureExitCodes" | "failure_exit_codes" => Ok(GeneratedField::FailureExitCodes),
                            "intervalSec" | "interval_sec" => Ok(GeneratedField::IntervalSec),
                            "timeoutSec" | "timeout_sec" => Ok(GeneratedField::TimeoutSec),
                            "startPeriodSec" | "start_period_sec" => Ok(GeneratedField::StartPeriodSec),
                            "failureThreshold" | "failure_threshold" => Ok(GeneratedField::FailureThreshold),
                            "timeoutThresholdSec" | "timeout_threshold_sec" => Ok(GeneratedField::TimeoutThresholdSec),
                            "maxRestarts" | "max_restarts" => Ok(GeneratedField::MaxRestarts),
                            "disabled" => Ok(GeneratedField::Disabled),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetVmHealthCheckRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SetVmHealthCheckRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetVmHealthCheckRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut http__ = None;
                let mut command__ = None;
                let mut failure_exit_codes__ = None;
                let mut interval_sec__ = None;
                let mut timeout_sec__ = None;
                let mut start_period_sec__ = None;
                let mut failure_threshold__ = None;
                let mut timeout_threshold_sec__ = None;
                let mut max_restarts__ = None;
                let mut disabled__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Http => {
                            if http__.is_some() {
                                return Err(serde::de::Error::duplicate_field("http"));
                            }
                            http__ = map_.next_value()?;
                        }
                        GeneratedField::Command => {
                            if command__.is_some() {
                                return Err(serde::de::Error::duplicate_field("command"));
                            }
                            command__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FailureExitCodes => {
                            if failure_exit_codes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("failureExitCodes"));
                            }
                            failure_exit_codes__ = 
                                Some(map_.next_value::<Vec<::pbjson::private::NumberDeserialize<_>>>()?
                                    .into_iter().map(|x| x.0).collect())
                            ;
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
                        GeneratedField::StartPeriodSec => {
                            if start_period_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startPeriodSec"));
                            }
                            start_period_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::FailureThreshold => {
                            if failure_threshold__.is_some() {
                                return Err(serde::de::Error::duplicate_field("failureThreshold"));
                            }
                            failure_threshold__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TimeoutThresholdSec => {
                            if timeout_threshold_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timeoutThresholdSec"));
                            }
                            timeout_threshold_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxRestarts => {
                            if max_restarts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxRestarts"));
                            }
                            max_restarts__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Disabled => {
                            if disabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("disabled"));
                            }
                            disabled__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetVmHealthCheckRequest {
                    http: http__,
                    command: command__.unwrap_or_default(),
                    failure_exit_codes: failure_exit_codes__.unwrap_or_default(),
                    interval_sec: interval_sec__.unwrap_or_default(),
                    timeout_sec: timeout_sec__.unwrap_or_default(),
                    start_period_sec: start_period_sec__.unwrap_or_default(),
                    failure_threshold: failure_threshold__.unwrap_or_default(),
                    timeout_threshold_sec: timeout_threshold_sec__.unwrap_or_default(),
                    max_restarts: max_restarts__.unwrap_or_default(),
                    disabled: disabled__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SetVmHealthCheckRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetVmImageRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.image.is_empty() {
            len += 1;
        }
        if self.allow_root.is_some() {
            len += 1;
        }
        if !self.allow_root_reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SetVmImageRequest", len)?;
        if !self.image.is_empty() {
            struct_ser.serialize_field("image", &self.image)?;
        }
        if let Some(v) = self.allow_root.as_ref() {
            struct_ser.serialize_field("allow_root", v)?;
        }
        if !self.allow_root_reason.is_empty() {
            struct_ser.serialize_field("allow_root_reason", &self.allow_root_reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetVmImageRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "image",
            "allow_root",
            "allowRoot",
            "allow_root_reason",
            "allowRootReason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Image,
            AllowRoot,
            AllowRootReason,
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
                            "image" => Ok(GeneratedField::Image),
                            "allowRoot" | "allow_root" => Ok(GeneratedField::AllowRoot),
                            "allowRootReason" | "allow_root_reason" => Ok(GeneratedField::AllowRootReason),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetVmImageRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SetVmImageRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetVmImageRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut image__ = None;
                let mut allow_root__ = None;
                let mut allow_root_reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllowRoot => {
                            if allow_root__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowRoot"));
                            }
                            allow_root__ = map_.next_value()?;
                        }
                        GeneratedField::AllowRootReason => {
                            if allow_root_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowRootReason"));
                            }
                            allow_root_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetVmImageRequest {
                    image: image__.unwrap_or_default(),
                    allow_root: allow_root__,
                    allow_root_reason: allow_root_reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SetVmImageRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetVmResourcesRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.cores.is_some() {
            len += 1;
        }
        if self.memory_mib.is_some() {
            len += 1;
        }
        if self.memory_gib.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SetVmResourcesRequest", len)?;
        if let Some(v) = self.cores.as_ref() {
            struct_ser.serialize_field("cores", v)?;
        }
        if let Some(v) = self.memory_mib.as_ref() {
            struct_ser.serialize_field("memory_mib", v)?;
        }
        if let Some(v) = self.memory_gib.as_ref() {
            struct_ser.serialize_field("memory_gib", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetVmResourcesRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "cores",
            "memory_mib",
            "memoryMib",
            "memory_gib",
            "memoryGib",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Cores,
            MemoryMib,
            MemoryGib,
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
                            "memoryGib" | "memory_gib" => Ok(GeneratedField::MemoryGib),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetVmResourcesRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SetVmResourcesRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetVmResourcesRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut cores__ = None;
                let mut memory_mib__ = None;
                let mut memory_gib__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Cores => {
                            if cores__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cores"));
                            }
                            cores__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::MemoryMib => {
                            if memory_mib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memoryMib"));
                            }
                            memory_mib__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::MemoryGib => {
                            if memory_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memoryGib"));
                            }
                            memory_gib__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetVmResourcesRequest {
                    cores: cores__,
                    memory_mib: memory_mib__,
                    memory_gib: memory_gib__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SetVmResourcesRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetVmRestartPolicyRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.restart_policy.is_empty() {
            len += 1;
        }
        if !self.restart_strategy.is_empty() {
            len += 1;
        }
        if self.restart_max_tries.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SetVmRestartPolicyRequest", len)?;
        if !self.restart_policy.is_empty() {
            struct_ser.serialize_field("restart_policy", &self.restart_policy)?;
        }
        if !self.restart_strategy.is_empty() {
            struct_ser.serialize_field("restart_strategy", &self.restart_strategy)?;
        }
        if let Some(v) = self.restart_max_tries.as_ref() {
            struct_ser.serialize_field("restart_max_tries", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetVmRestartPolicyRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "restart_policy",
            "restartPolicy",
            "restart_strategy",
            "restartStrategy",
            "restart_max_tries",
            "restartMaxTries",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            RestartPolicy,
            RestartStrategy,
            RestartMaxTries,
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
                            "restartPolicy" | "restart_policy" => Ok(GeneratedField::RestartPolicy),
                            "restartStrategy" | "restart_strategy" => Ok(GeneratedField::RestartStrategy),
                            "restartMaxTries" | "restart_max_tries" => Ok(GeneratedField::RestartMaxTries),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetVmRestartPolicyRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SetVmRestartPolicyRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetVmRestartPolicyRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut restart_policy__ = None;
                let mut restart_strategy__ = None;
                let mut restart_max_tries__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::RestartPolicy => {
                            if restart_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartPolicy"));
                            }
                            restart_policy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RestartStrategy => {
                            if restart_strategy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartStrategy"));
                            }
                            restart_strategy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RestartMaxTries => {
                            if restart_max_tries__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartMaxTries"));
                            }
                            restart_max_tries__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetVmRestartPolicyRequest {
                    restart_policy: restart_policy__.unwrap_or_default(),
                    restart_strategy: restart_strategy__.unwrap_or_default(),
                    restart_max_tries: restart_max_tries__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SetVmRestartPolicyRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StartVmRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.secret_files.is_empty() {
            len += 1;
        }
        if !self.secret_files_on_restart.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.StartVmRequest", len)?;
        if !self.secret_files.is_empty() {
            struct_ser.serialize_field("secret_files", &self.secret_files)?;
        }
        if !self.secret_files_on_restart.is_empty() {
            struct_ser.serialize_field("secret_files_on_restart", &self.secret_files_on_restart)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StartVmRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "secret_files",
            "secretFiles",
            "secret_files_on_restart",
            "secretFilesOnRestart",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SecretFiles,
            SecretFilesOnRestart,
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
                            "secretFiles" | "secret_files" => Ok(GeneratedField::SecretFiles),
                            "secretFilesOnRestart" | "secret_files_on_restart" => Ok(GeneratedField::SecretFilesOnRestart),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StartVmRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.StartVmRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StartVmRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut secret_files__ = None;
                let mut secret_files_on_restart__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SecretFiles => {
                            if secret_files__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretFiles"));
                            }
                            secret_files__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretFilesOnRestart => {
                            if secret_files_on_restart__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretFilesOnRestart"));
                            }
                            secret_files_on_restart__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(StartVmRequest {
                    secret_files: secret_files__.unwrap_or_default(),
                    secret_files_on_restart: secret_files_on_restart__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.StartVmRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StopVmRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.grace_sec.is_some() {
            len += 1;
        }
        if self.r#async {
            len += 1;
        }
        if self.force {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.StopVmRequest", len)?;
        if let Some(v) = self.grace_sec.as_ref() {
            struct_ser.serialize_field("grace_sec", v)?;
        }
        if self.r#async {
            struct_ser.serialize_field("async", &self.r#async)?;
        }
        if self.force {
            struct_ser.serialize_field("force", &self.force)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StopVmRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "grace_sec",
            "graceSec",
            "async",
            "force",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            GraceSec,
            Async,
            Force,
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
                            "graceSec" | "grace_sec" => Ok(GeneratedField::GraceSec),
                            "async" => Ok(GeneratedField::Async),
                            "force" => Ok(GeneratedField::Force),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StopVmRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.StopVmRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StopVmRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut grace_sec__ = None;
                let mut r#async__ = None;
                let mut force__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::GraceSec => {
                            if grace_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("graceSec"));
                            }
                            grace_sec__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Async => {
                            if r#async__.is_some() {
                                return Err(serde::de::Error::duplicate_field("async"));
                            }
                            r#async__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Force => {
                            if force__.is_some() {
                                return Err(serde::de::Error::duplicate_field("force"));
                            }
                            force__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(StopVmRequest {
                    grace_sec: grace_sec__,
                    r#async: r#async__.unwrap_or_default(),
                    force: force__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.StopVmRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SubmitJobRequest {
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
        if !self.owner.is_empty() {
            len += 1;
        }
        if self.priority != 0 {
            len += 1;
        }
        if !self.lane.is_empty() {
            len += 1;
        }
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.notes.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.server.is_some() {
            len += 1;
        }
        if !self.steps.is_empty() {
            len += 1;
        }
        if self.guards.is_some() {
            len += 1;
        }
        if self.notify.is_some() {
            len += 1;
        }
        if self.gpu_clocks.is_some() {
            len += 1;
        }
        if self.gpu_settle_s.is_some() {
            len += 1;
        }
        if !self.start_when.is_empty() {
            len += 1;
        }
        if !self.start_after.is_empty() {
            len += 1;
        }
        if self.quiet.is_some() {
            len += 1;
        }
        if self.build.is_some() {
            len += 1;
        }
        if self.output_sink.is_some() {
            len += 1;
        }
        if self.place.is_some() {
            len += 1;
        }
        if !self.device_classes.is_empty() {
            len += 1;
        }
        if !self.capabilities.is_empty() {
            len += 1;
        }
        if !self.tolerations.is_empty() {
            len += 1;
        }
        if !self.principal.is_empty() {
            len += 1;
        }
        if !self.remote_devices.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SubmitJobRequest", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if self.priority != 0 {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.lane.is_empty() {
            struct_ser.serialize_field("lane", &self.lane)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.notes.is_empty() {
            struct_ser.serialize_field("notes", &self.notes)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.server.as_ref() {
            struct_ser.serialize_field("server", v)?;
        }
        if !self.steps.is_empty() {
            struct_ser.serialize_field("steps", &self.steps)?;
        }
        if let Some(v) = self.guards.as_ref() {
            struct_ser.serialize_field("guards", v)?;
        }
        if let Some(v) = self.notify.as_ref() {
            struct_ser.serialize_field("notify", v)?;
        }
        if let Some(v) = self.gpu_clocks.as_ref() {
            struct_ser.serialize_field("gpu_clocks", v)?;
        }
        if let Some(v) = self.gpu_settle_s.as_ref() {
            struct_ser.serialize_field("gpu_settle_s", v)?;
        }
        if !self.start_when.is_empty() {
            struct_ser.serialize_field("start_when", &self.start_when)?;
        }
        if !self.start_after.is_empty() {
            struct_ser.serialize_field("start_after", &self.start_after)?;
        }
        if let Some(v) = self.quiet.as_ref() {
            struct_ser.serialize_field("quiet", v)?;
        }
        if let Some(v) = self.build.as_ref() {
            struct_ser.serialize_field("build", v)?;
        }
        if let Some(v) = self.output_sink.as_ref() {
            struct_ser.serialize_field("output_sink", v)?;
        }
        if let Some(v) = self.place.as_ref() {
            struct_ser.serialize_field("place", v)?;
        }
        if !self.device_classes.is_empty() {
            struct_ser.serialize_field("device_classes", &self.device_classes)?;
        }
        if !self.capabilities.is_empty() {
            struct_ser.serialize_field("capabilities", &self.capabilities)?;
        }
        if !self.tolerations.is_empty() {
            struct_ser.serialize_field("tolerations", &self.tolerations)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if !self.remote_devices.is_empty() {
            struct_ser.serialize_field("remote_devices", &self.remote_devices)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SubmitJobRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "owner",
            "priority",
            "lane",
            "kind",
            "notes",
            "labels",
            "server",
            "steps",
            "guards",
            "notify",
            "gpu_clocks",
            "gpuClocks",
            "gpu_settle_s",
            "gpuSettleS",
            "start_when",
            "startWhen",
            "start_after",
            "startAfter",
            "quiet",
            "build",
            "output_sink",
            "outputSink",
            "place",
            "device_classes",
            "deviceClasses",
            "capabilities",
            "tolerations",
            "principal",
            "remote_devices",
            "remoteDevices",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Owner,
            Priority,
            Lane,
            Kind,
            Notes,
            Labels,
            Server,
            Steps,
            Guards,
            Notify,
            GpuClocks,
            GpuSettleS,
            StartWhen,
            StartAfter,
            Quiet,
            Build,
            OutputSink,
            Place,
            DeviceClasses,
            Capabilities,
            Tolerations,
            Principal,
            RemoteDevices,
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
                            "owner" => Ok(GeneratedField::Owner),
                            "priority" => Ok(GeneratedField::Priority),
                            "lane" => Ok(GeneratedField::Lane),
                            "kind" => Ok(GeneratedField::Kind),
                            "notes" => Ok(GeneratedField::Notes),
                            "labels" => Ok(GeneratedField::Labels),
                            "server" => Ok(GeneratedField::Server),
                            "steps" => Ok(GeneratedField::Steps),
                            "guards" => Ok(GeneratedField::Guards),
                            "notify" => Ok(GeneratedField::Notify),
                            "gpuClocks" | "gpu_clocks" => Ok(GeneratedField::GpuClocks),
                            "gpuSettleS" | "gpu_settle_s" => Ok(GeneratedField::GpuSettleS),
                            "startWhen" | "start_when" => Ok(GeneratedField::StartWhen),
                            "startAfter" | "start_after" => Ok(GeneratedField::StartAfter),
                            "quiet" => Ok(GeneratedField::Quiet),
                            "build" => Ok(GeneratedField::Build),
                            "outputSink" | "output_sink" => Ok(GeneratedField::OutputSink),
                            "place" => Ok(GeneratedField::Place),
                            "deviceClasses" | "device_classes" => Ok(GeneratedField::DeviceClasses),
                            "capabilities" => Ok(GeneratedField::Capabilities),
                            "tolerations" => Ok(GeneratedField::Tolerations),
                            "principal" => Ok(GeneratedField::Principal),
                            "remoteDevices" | "remote_devices" => Ok(GeneratedField::RemoteDevices),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SubmitJobRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SubmitJobRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SubmitJobRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut owner__ = None;
                let mut priority__ = None;
                let mut lane__ = None;
                let mut kind__ = None;
                let mut notes__ = None;
                let mut labels__ = None;
                let mut server__ = None;
                let mut steps__ = None;
                let mut guards__ = None;
                let mut notify__ = None;
                let mut gpu_clocks__ = None;
                let mut gpu_settle_s__ = None;
                let mut start_when__ = None;
                let mut start_after__ = None;
                let mut quiet__ = None;
                let mut build__ = None;
                let mut output_sink__ = None;
                let mut place__ = None;
                let mut device_classes__ = None;
                let mut capabilities__ = None;
                let mut tolerations__ = None;
                let mut principal__ = None;
                let mut remote_devices__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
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
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Notes => {
                            if notes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("notes"));
                            }
                            notes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Server => {
                            if server__.is_some() {
                                return Err(serde::de::Error::duplicate_field("server"));
                            }
                            server__ = map_.next_value()?;
                        }
                        GeneratedField::Steps => {
                            if steps__.is_some() {
                                return Err(serde::de::Error::duplicate_field("steps"));
                            }
                            steps__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Guards => {
                            if guards__.is_some() {
                                return Err(serde::de::Error::duplicate_field("guards"));
                            }
                            guards__ = map_.next_value()?;
                        }
                        GeneratedField::Notify => {
                            if notify__.is_some() {
                                return Err(serde::de::Error::duplicate_field("notify"));
                            }
                            notify__ = map_.next_value()?;
                        }
                        GeneratedField::GpuClocks => {
                            if gpu_clocks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gpuClocks"));
                            }
                            gpu_clocks__ = map_.next_value()?;
                        }
                        GeneratedField::GpuSettleS => {
                            if gpu_settle_s__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gpuSettleS"));
                            }
                            gpu_settle_s__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::StartWhen => {
                            if start_when__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startWhen"));
                            }
                            start_when__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartAfter => {
                            if start_after__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startAfter"));
                            }
                            start_after__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Quiet => {
                            if quiet__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quiet"));
                            }
                            quiet__ = map_.next_value()?;
                        }
                        GeneratedField::Build => {
                            if build__.is_some() {
                                return Err(serde::de::Error::duplicate_field("build"));
                            }
                            build__ = map_.next_value()?;
                        }
                        GeneratedField::OutputSink => {
                            if output_sink__.is_some() {
                                return Err(serde::de::Error::duplicate_field("outputSink"));
                            }
                            output_sink__ = map_.next_value()?;
                        }
                        GeneratedField::Place => {
                            if place__.is_some() {
                                return Err(serde::de::Error::duplicate_field("place"));
                            }
                            place__ = map_.next_value()?;
                        }
                        GeneratedField::DeviceClasses => {
                            if device_classes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deviceClasses"));
                            }
                            device_classes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Capabilities => {
                            if capabilities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("capabilities"));
                            }
                            capabilities__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tolerations => {
                            if tolerations__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tolerations"));
                            }
                            tolerations__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RemoteDevices => {
                            if remote_devices__.is_some() {
                                return Err(serde::de::Error::duplicate_field("remoteDevices"));
                            }
                            remote_devices__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SubmitJobRequest {
                    id: id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    lane: lane__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    notes: notes__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    server: server__,
                    steps: steps__.unwrap_or_default(),
                    guards: guards__,
                    notify: notify__,
                    gpu_clocks: gpu_clocks__,
                    gpu_settle_s: gpu_settle_s__,
                    start_when: start_when__.unwrap_or_default(),
                    start_after: start_after__.unwrap_or_default(),
                    quiet: quiet__,
                    build: build__,
                    output_sink: output_sink__,
                    place: place__,
                    device_classes: device_classes__.unwrap_or_default(),
                    capabilities: capabilities__.unwrap_or_default(),
                    tolerations: tolerations__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    remote_devices: remote_devices__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SubmitJobRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SyncImageRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.peer.is_empty() {
            len += 1;
        }
        if !self.link.is_empty() {
            len += 1;
        }
        if self.r#async {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.SyncImageRequest", len)?;
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.peer.is_empty() {
            struct_ser.serialize_field("peer", &self.peer)?;
        }
        if !self.link.is_empty() {
            struct_ser.serialize_field("link", &self.link)?;
        }
        if self.r#async {
            struct_ser.serialize_field("async", &self.r#async)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SyncImageRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ref",
            "peer",
            "link",
            "async",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Ref,
            Peer,
            Link,
            Async,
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
                            "ref" => Ok(GeneratedField::Ref),
                            "peer" => Ok(GeneratedField::Peer),
                            "link" => Ok(GeneratedField::Link),
                            "async" => Ok(GeneratedField::Async),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SyncImageRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.SyncImageRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SyncImageRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#ref__ = None;
                let mut peer__ = None;
                let mut link__ = None;
                let mut r#async__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Peer => {
                            if peer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("peer"));
                            }
                            peer__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Link => {
                            if link__.is_some() {
                                return Err(serde::de::Error::duplicate_field("link"));
                            }
                            link__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Async => {
                            if r#async__.is_some() {
                                return Err(serde::de::Error::duplicate_field("async"));
                            }
                            r#async__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SyncImageRequest {
                    r#ref: r#ref__.unwrap_or_default(),
                    peer: peer__.unwrap_or_default(),
                    link: link__.unwrap_or_default(),
                    r#async: r#async__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.SyncImageRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateDriveSnapshotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.expires_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.UpdateDriveSnapshotRequest", len)?;
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateDriveSnapshotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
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
            type Value = UpdateDriveSnapshotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.UpdateDriveSnapshotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateDriveSnapshotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                Ok(UpdateDriveSnapshotRequest {
                    expires_at: expires_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.UpdateDriveSnapshotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateDriveSnapshotScheduleRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.name.is_some() {
            len += 1;
        }
        if self.drive.is_some() {
            len += 1;
        }
        if self.owner.is_some() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if self.all.is_some() {
            len += 1;
        }
        if self.interval.is_some() {
            len += 1;
        }
        if self.offset.is_some() {
            len += 1;
        }
        if self.keep.is_some() {
            len += 1;
        }
        if self.max_age.is_some() {
            len += 1;
        }
        if self.snapshot_space_bytes.is_some() {
            len += 1;
        }
        if self.enabled.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.UpdateDriveSnapshotScheduleRequest", len)?;
        if let Some(v) = self.name.as_ref() {
            struct_ser.serialize_field("name", v)?;
        }
        if let Some(v) = self.drive.as_ref() {
            struct_ser.serialize_field("drive", v)?;
        }
        if let Some(v) = self.owner.as_ref() {
            struct_ser.serialize_field("owner", v)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if let Some(v) = self.all.as_ref() {
            struct_ser.serialize_field("all", v)?;
        }
        if let Some(v) = self.interval.as_ref() {
            struct_ser.serialize_field("interval", v)?;
        }
        if let Some(v) = self.offset.as_ref() {
            struct_ser.serialize_field("offset", v)?;
        }
        if let Some(v) = self.keep.as_ref() {
            struct_ser.serialize_field("keep", v)?;
        }
        if let Some(v) = self.max_age.as_ref() {
            struct_ser.serialize_field("max_age", v)?;
        }
        if let Some(v) = self.snapshot_space_bytes.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("snapshot_space_bytes", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.enabled.as_ref() {
            struct_ser.serialize_field("enabled", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateDriveSnapshotScheduleRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "drive",
            "owner",
            "tags",
            "all",
            "interval",
            "offset",
            "keep",
            "max_age",
            "maxAge",
            "snapshot_space_bytes",
            "snapshotSpaceBytes",
            "enabled",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Drive,
            Owner,
            Tags,
            All,
            Interval,
            Offset,
            Keep,
            MaxAge,
            SnapshotSpaceBytes,
            Enabled,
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
                            "drive" => Ok(GeneratedField::Drive),
                            "owner" => Ok(GeneratedField::Owner),
                            "tags" => Ok(GeneratedField::Tags),
                            "all" => Ok(GeneratedField::All),
                            "interval" => Ok(GeneratedField::Interval),
                            "offset" => Ok(GeneratedField::Offset),
                            "keep" => Ok(GeneratedField::Keep),
                            "maxAge" | "max_age" => Ok(GeneratedField::MaxAge),
                            "snapshotSpaceBytes" | "snapshot_space_bytes" => Ok(GeneratedField::SnapshotSpaceBytes),
                            "enabled" => Ok(GeneratedField::Enabled),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateDriveSnapshotScheduleRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.UpdateDriveSnapshotScheduleRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateDriveSnapshotScheduleRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut drive__ = None;
                let mut owner__ = None;
                let mut tags__ = None;
                let mut all__ = None;
                let mut interval__ = None;
                let mut offset__ = None;
                let mut keep__ = None;
                let mut max_age__ = None;
                let mut snapshot_space_bytes__ = None;
                let mut enabled__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = map_.next_value()?;
                        }
                        GeneratedField::Drive => {
                            if drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drive"));
                            }
                            drive__ = map_.next_value()?;
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = map_.next_value()?;
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::All => {
                            if all__.is_some() {
                                return Err(serde::de::Error::duplicate_field("all"));
                            }
                            all__ = map_.next_value()?;
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = map_.next_value()?;
                        }
                        GeneratedField::Offset => {
                            if offset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("offset"));
                            }
                            offset__ = map_.next_value()?;
                        }
                        GeneratedField::Keep => {
                            if keep__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keep"));
                            }
                            keep__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::MaxAge => {
                            if max_age__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxAge"));
                            }
                            max_age__ = map_.next_value()?;
                        }
                        GeneratedField::SnapshotSpaceBytes => {
                            if snapshot_space_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotSpaceBytes"));
                            }
                            snapshot_space_bytes__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Enabled => {
                            if enabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enabled"));
                            }
                            enabled__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateDriveSnapshotScheduleRequest {
                    name: name__,
                    drive: drive__,
                    owner: owner__,
                    tags: tags__.unwrap_or_default(),
                    all: all__,
                    interval: interval__,
                    offset: offset__,
                    keep: keep__,
                    max_age: max_age__,
                    snapshot_space_bytes: snapshot_space_bytes__,
                    enabled: enabled__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.UpdateDriveSnapshotScheduleRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateProvisioningTemplateRequest {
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
        if !self.distro.is_empty() {
            len += 1;
        }
        if !self.script.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.UpdateProvisioningTemplateRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.distro.is_empty() {
            struct_ser.serialize_field("distro", &self.distro)?;
        }
        if !self.script.is_empty() {
            struct_ser.serialize_field("script", &self.script)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateProvisioningTemplateRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "distro",
            "script",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Distro,
            Script,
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
                            "distro" => Ok(GeneratedField::Distro),
                            "script" => Ok(GeneratedField::Script),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateProvisioningTemplateRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.UpdateProvisioningTemplateRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateProvisioningTemplateRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut distro__ = None;
                let mut script__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Distro => {
                            if distro__.is_some() {
                                return Err(serde::de::Error::duplicate_field("distro"));
                            }
                            distro__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Script => {
                            if script__.is_some() {
                                return Err(serde::de::Error::duplicate_field("script"));
                            }
                            script__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateProvisioningTemplateRequest {
                    name: name__.unwrap_or_default(),
                    distro: distro__.unwrap_or_default(),
                    script: script__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.UpdateProvisioningTemplateRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateVmRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.root_size.is_empty() {
            len += 1;
        }
        if self.shell.is_some() {
            len += 1;
        }
        if self.stop_grace_sec.is_some() {
            len += 1;
        }
        if self.runs_as.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.UpdateVmRequest", len)?;
        if !self.root_size.is_empty() {
            struct_ser.serialize_field("root_size", &self.root_size)?;
        }
        if let Some(v) = self.shell.as_ref() {
            struct_ser.serialize_field("shell", v)?;
        }
        if let Some(v) = self.stop_grace_sec.as_ref() {
            struct_ser.serialize_field("stop_grace_sec", v)?;
        }
        if let Some(v) = self.runs_as.as_ref() {
            struct_ser.serialize_field("runs_as", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateVmRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "root_size",
            "rootSize",
            "shell",
            "stop_grace_sec",
            "stopGraceSec",
            "runs_as",
            "runsAs",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            RootSize,
            Shell,
            StopGraceSec,
            RunsAs,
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
                            "rootSize" | "root_size" => Ok(GeneratedField::RootSize),
                            "shell" => Ok(GeneratedField::Shell),
                            "stopGraceSec" | "stop_grace_sec" => Ok(GeneratedField::StopGraceSec),
                            "runsAs" | "runs_as" => Ok(GeneratedField::RunsAs),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateVmRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.UpdateVmRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateVmRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut root_size__ = None;
                let mut shell__ = None;
                let mut stop_grace_sec__ = None;
                let mut runs_as__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::RootSize => {
                            if root_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rootSize"));
                            }
                            root_size__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Shell => {
                            if shell__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shell"));
                            }
                            shell__ = map_.next_value()?;
                        }
                        GeneratedField::StopGraceSec => {
                            if stop_grace_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stopGraceSec"));
                            }
                            stop_grace_sec__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::RunsAs => {
                            if runs_as__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runsAs"));
                            }
                            runs_as__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateVmRequest {
                    root_size: root_size__.unwrap_or_default(),
                    shell: shell__,
                    stop_grace_sec: stop_grace_sec__,
                    runs_as: runs_as__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.UpdateVmRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VirtualNetwork {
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
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.cidr.is_empty() {
            len += 1;
        }
        if !self.gateway.is_empty() {
            len += 1;
        }
        if !self.bridge_name.is_empty() {
            len += 1;
        }
        if !self.isolation.is_empty() {
            len += 1;
        }
        if self.vpn_expose {
            len += 1;
        }
        if !self.firewall_rules.is_empty() {
            len += 1;
        }
        if !self.created_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VirtualNetwork", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.cidr.is_empty() {
            struct_ser.serialize_field("cidr", &self.cidr)?;
        }
        if !self.gateway.is_empty() {
            struct_ser.serialize_field("gateway", &self.gateway)?;
        }
        if !self.bridge_name.is_empty() {
            struct_ser.serialize_field("bridge_name", &self.bridge_name)?;
        }
        if !self.isolation.is_empty() {
            struct_ser.serialize_field("isolation", &self.isolation)?;
        }
        if self.vpn_expose {
            struct_ser.serialize_field("vpn_expose", &self.vpn_expose)?;
        }
        if !self.firewall_rules.is_empty() {
            struct_ser.serialize_field("firewall_rules", &self.firewall_rules)?;
        }
        if !self.created_at.is_empty() {
            struct_ser.serialize_field("created_at", &self.created_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VirtualNetwork {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "node_id",
            "nodeId",
            "name",
            "cidr",
            "gateway",
            "bridge_name",
            "bridgeName",
            "isolation",
            "vpn_expose",
            "vpnExpose",
            "firewall_rules",
            "firewallRules",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            NodeId,
            Name,
            Cidr,
            Gateway,
            BridgeName,
            Isolation,
            VpnExpose,
            FirewallRules,
            CreatedAt,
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
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "name" => Ok(GeneratedField::Name),
                            "cidr" => Ok(GeneratedField::Cidr),
                            "gateway" => Ok(GeneratedField::Gateway),
                            "bridgeName" | "bridge_name" => Ok(GeneratedField::BridgeName),
                            "isolation" => Ok(GeneratedField::Isolation),
                            "vpnExpose" | "vpn_expose" => Ok(GeneratedField::VpnExpose),
                            "firewallRules" | "firewall_rules" => Ok(GeneratedField::FirewallRules),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VirtualNetwork;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VirtualNetwork")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VirtualNetwork, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut node_id__ = None;
                let mut name__ = None;
                let mut cidr__ = None;
                let mut gateway__ = None;
                let mut bridge_name__ = None;
                let mut isolation__ = None;
                let mut vpn_expose__ = None;
                let mut firewall_rules__ = None;
                let mut created_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeId => {
                            if node_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeId"));
                            }
                            node_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Cidr => {
                            if cidr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cidr"));
                            }
                            cidr__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Gateway => {
                            if gateway__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gateway"));
                            }
                            gateway__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BridgeName => {
                            if bridge_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bridgeName"));
                            }
                            bridge_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Isolation => {
                            if isolation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("isolation"));
                            }
                            isolation__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VpnExpose => {
                            if vpn_expose__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vpnExpose"));
                            }
                            vpn_expose__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FirewallRules => {
                            if firewall_rules__.is_some() {
                                return Err(serde::de::Error::duplicate_field("firewallRules"));
                            }
                            firewall_rules__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VirtualNetwork {
                    id: id__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    cidr: cidr__.unwrap_or_default(),
                    gateway: gateway__.unwrap_or_default(),
                    bridge_name: bridge_name__.unwrap_or_default(),
                    isolation: isolation__.unwrap_or_default(),
                    vpn_expose: vpn_expose__.unwrap_or_default(),
                    firewall_rules: firewall_rules__.unwrap_or_default(),
                    created_at: created_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VirtualNetwork", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Vm {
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
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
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
        if !self.ip.is_empty() {
            len += 1;
        }
        if !self.gateway.is_empty() {
            len += 1;
        }
        if !self.network_id.is_empty() {
            len += 1;
        }
        if self.dns.is_some() {
            len += 1;
        }
        if !self.root_size.is_empty() {
            len += 1;
        }
        if self.cores != 0 {
            len += 1;
        }
        if self.memory_mib != 0 {
            len += 1;
        }
        if self.memory_gib != 0 {
            len += 1;
        }
        if self.idle_timeout_sec != 0 {
            len += 1;
        }
        if self.max_duration_sec != 0 {
            len += 1;
        }
        if self.stopped_ttl_sec != 0 {
            len += 1;
        }
        if self.stop_grace_sec != 0 {
            len += 1;
        }
        if !self.runs_as.is_empty() {
            len += 1;
        }
        if self.draining {
            len += 1;
        }
        if !self.drain_deadline.is_empty() {
            len += 1;
        }
        if self.stop_hold {
            len += 1;
        }
        if self.held {
            len += 1;
        }
        if self.hold_generation != 0 {
            len += 1;
        }
        if !self.hold_id.is_empty() {
            len += 1;
        }
        if !self.hold_reason.is_empty() {
            len += 1;
        }
        if !self.held_by.is_empty() {
            len += 1;
        }
        if self.hold.is_some() {
            len += 1;
        }
        if self.paused {
            len += 1;
        }
        if self.last_exit_code.is_some() {
            len += 1;
        }
        if !self.exit_reason.is_empty() {
            len += 1;
        }
        if !self.exit_detail.is_empty() {
            len += 1;
        }
        if !self.restart_policy.is_empty() {
            len += 1;
        }
        if !self.restart_strategy.is_empty() {
            len += 1;
        }
        if self.restart_max_tries != 0 {
            len += 1;
        }
        if self.restart_tries != 0 {
            len += 1;
        }
        if self.restart_gave_up {
            len += 1;
        }
        if self.health_check.is_some() {
            len += 1;
        }
        if self.health.is_some() {
            len += 1;
        }
        if !self.shell.is_empty() {
            len += 1;
        }
        if self.init {
            len += 1;
        }
        if self.nested_containers {
            len += 1;
        }
        if !self.env.is_empty() {
            len += 1;
        }
        if !self.secrets.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if !self.shares.is_empty() {
            len += 1;
        }
        if !self.share_mounts.is_empty() {
            len += 1;
        }
        if !self.user.is_empty() {
            len += 1;
        }
        if !self.additional_gids.is_empty() {
            len += 1;
        }
        if self.allow_root {
            len += 1;
        }
        if !self.allow_root_reason.is_empty() {
            len += 1;
        }
        if !self.template_id.is_empty() {
            len += 1;
        }
        if !self.script_override.is_empty() {
            len += 1;
        }
        if !self.created_at.is_empty() {
            len += 1;
        }
        if !self.started_at.is_empty() {
            len += 1;
        }
        if !self.stopped_at.is_empty() {
            len += 1;
        }
        if !self.remote_devices.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.endpoints.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.Vm", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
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
        if !self.ip.is_empty() {
            struct_ser.serialize_field("ip", &self.ip)?;
        }
        if !self.gateway.is_empty() {
            struct_ser.serialize_field("gateway", &self.gateway)?;
        }
        if !self.network_id.is_empty() {
            struct_ser.serialize_field("network_id", &self.network_id)?;
        }
        if let Some(v) = self.dns.as_ref() {
            struct_ser.serialize_field("dns", v)?;
        }
        if !self.root_size.is_empty() {
            struct_ser.serialize_field("root_size", &self.root_size)?;
        }
        if self.cores != 0 {
            struct_ser.serialize_field("cores", &self.cores)?;
        }
        if self.memory_mib != 0 {
            struct_ser.serialize_field("memory_mib", &self.memory_mib)?;
        }
        if self.memory_gib != 0 {
            struct_ser.serialize_field("memory_gib", &self.memory_gib)?;
        }
        if self.idle_timeout_sec != 0 {
            struct_ser.serialize_field("idle_timeout_sec", &self.idle_timeout_sec)?;
        }
        if self.max_duration_sec != 0 {
            struct_ser.serialize_field("max_duration_sec", &self.max_duration_sec)?;
        }
        if self.stopped_ttl_sec != 0 {
            struct_ser.serialize_field("stopped_ttl_sec", &self.stopped_ttl_sec)?;
        }
        if self.stop_grace_sec != 0 {
            struct_ser.serialize_field("stop_grace_sec", &self.stop_grace_sec)?;
        }
        if !self.runs_as.is_empty() {
            struct_ser.serialize_field("runs_as", &self.runs_as)?;
        }
        if self.draining {
            struct_ser.serialize_field("draining", &self.draining)?;
        }
        if !self.drain_deadline.is_empty() {
            struct_ser.serialize_field("drain_deadline", &self.drain_deadline)?;
        }
        if self.stop_hold {
            struct_ser.serialize_field("stop_hold", &self.stop_hold)?;
        }
        if self.held {
            struct_ser.serialize_field("held", &self.held)?;
        }
        if self.hold_generation != 0 {
            struct_ser.serialize_field("hold_generation", &self.hold_generation)?;
        }
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
        }
        if !self.hold_reason.is_empty() {
            struct_ser.serialize_field("hold_reason", &self.hold_reason)?;
        }
        if !self.held_by.is_empty() {
            struct_ser.serialize_field("held_by", &self.held_by)?;
        }
        if let Some(v) = self.hold.as_ref() {
            struct_ser.serialize_field("hold", v)?;
        }
        if self.paused {
            struct_ser.serialize_field("paused", &self.paused)?;
        }
        if let Some(v) = self.last_exit_code.as_ref() {
            struct_ser.serialize_field("last_exit_code", v)?;
        }
        if !self.exit_reason.is_empty() {
            struct_ser.serialize_field("exit_reason", &self.exit_reason)?;
        }
        if !self.exit_detail.is_empty() {
            struct_ser.serialize_field("exit_detail", &self.exit_detail)?;
        }
        if !self.restart_policy.is_empty() {
            struct_ser.serialize_field("restart_policy", &self.restart_policy)?;
        }
        if !self.restart_strategy.is_empty() {
            struct_ser.serialize_field("restart_strategy", &self.restart_strategy)?;
        }
        if self.restart_max_tries != 0 {
            struct_ser.serialize_field("restart_max_tries", &self.restart_max_tries)?;
        }
        if self.restart_tries != 0 {
            struct_ser.serialize_field("restart_tries", &self.restart_tries)?;
        }
        if self.restart_gave_up {
            struct_ser.serialize_field("restart_gave_up", &self.restart_gave_up)?;
        }
        if let Some(v) = self.health_check.as_ref() {
            struct_ser.serialize_field("health_check", v)?;
        }
        if let Some(v) = self.health.as_ref() {
            struct_ser.serialize_field("health", v)?;
        }
        if !self.shell.is_empty() {
            struct_ser.serialize_field("shell", &self.shell)?;
        }
        if self.init {
            struct_ser.serialize_field("init", &self.init)?;
        }
        if self.nested_containers {
            struct_ser.serialize_field("nested_containers", &self.nested_containers)?;
        }
        if !self.env.is_empty() {
            struct_ser.serialize_field("env", &self.env)?;
        }
        if !self.secrets.is_empty() {
            struct_ser.serialize_field("secrets", &self.secrets)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if !self.shares.is_empty() {
            struct_ser.serialize_field("shares", &self.shares)?;
        }
        if !self.share_mounts.is_empty() {
            struct_ser.serialize_field("share_mounts", &self.share_mounts)?;
        }
        if !self.user.is_empty() {
            struct_ser.serialize_field("user", &self.user)?;
        }
        if !self.additional_gids.is_empty() {
            struct_ser.serialize_field("additional_gids", &self.additional_gids)?;
        }
        if self.allow_root {
            struct_ser.serialize_field("allow_root", &self.allow_root)?;
        }
        if !self.allow_root_reason.is_empty() {
            struct_ser.serialize_field("allow_root_reason", &self.allow_root_reason)?;
        }
        if !self.template_id.is_empty() {
            struct_ser.serialize_field("template_id", &self.template_id)?;
        }
        if !self.script_override.is_empty() {
            struct_ser.serialize_field("script_override", &self.script_override)?;
        }
        if !self.created_at.is_empty() {
            struct_ser.serialize_field("created_at", &self.created_at)?;
        }
        if !self.started_at.is_empty() {
            struct_ser.serialize_field("started_at", &self.started_at)?;
        }
        if !self.stopped_at.is_empty() {
            struct_ser.serialize_field("stopped_at", &self.stopped_at)?;
        }
        if !self.remote_devices.is_empty() {
            struct_ser.serialize_field("remote_devices", &self.remote_devices)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.endpoints.is_empty() {
            struct_ser.serialize_field("endpoints", &self.endpoints)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Vm {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "node_id",
            "nodeId",
            "owner",
            "name",
            "tags",
            "state",
            "image",
            "runtime",
            "ip",
            "gateway",
            "network_id",
            "networkId",
            "dns",
            "root_size",
            "rootSize",
            "cores",
            "memory_mib",
            "memoryMib",
            "memory_gib",
            "memoryGib",
            "idle_timeout_sec",
            "idleTimeoutSec",
            "max_duration_sec",
            "maxDurationSec",
            "stopped_ttl_sec",
            "stoppedTtlSec",
            "stop_grace_sec",
            "stopGraceSec",
            "runs_as",
            "runsAs",
            "draining",
            "drain_deadline",
            "drainDeadline",
            "stop_hold",
            "stopHold",
            "held",
            "hold_generation",
            "holdGeneration",
            "hold_id",
            "holdId",
            "hold_reason",
            "holdReason",
            "held_by",
            "heldBy",
            "hold",
            "paused",
            "last_exit_code",
            "lastExitCode",
            "exit_reason",
            "exitReason",
            "exit_detail",
            "exitDetail",
            "restart_policy",
            "restartPolicy",
            "restart_strategy",
            "restartStrategy",
            "restart_max_tries",
            "restartMaxTries",
            "restart_tries",
            "restartTries",
            "restart_gave_up",
            "restartGaveUp",
            "health_check",
            "healthCheck",
            "health",
            "shell",
            "init",
            "nested_containers",
            "nestedContainers",
            "env",
            "secrets",
            "labels",
            "shares",
            "share_mounts",
            "shareMounts",
            "user",
            "additional_gids",
            "additionalGids",
            "allow_root",
            "allowRoot",
            "allow_root_reason",
            "allowRootReason",
            "template_id",
            "templateId",
            "script_override",
            "scriptOverride",
            "created_at",
            "createdAt",
            "started_at",
            "startedAt",
            "stopped_at",
            "stoppedAt",
            "remote_devices",
            "remoteDevices",
            "project_id",
            "projectId",
            "endpoints",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            NodeId,
            Owner,
            Name,
            Tags,
            State,
            Image,
            Runtime,
            Ip,
            Gateway,
            NetworkId,
            Dns,
            RootSize,
            Cores,
            MemoryMib,
            MemoryGib,
            IdleTimeoutSec,
            MaxDurationSec,
            StoppedTtlSec,
            StopGraceSec,
            RunsAs,
            Draining,
            DrainDeadline,
            StopHold,
            Held,
            HoldGeneration,
            HoldId,
            HoldReason,
            HeldBy,
            Hold,
            Paused,
            LastExitCode,
            ExitReason,
            ExitDetail,
            RestartPolicy,
            RestartStrategy,
            RestartMaxTries,
            RestartTries,
            RestartGaveUp,
            HealthCheck,
            Health,
            Shell,
            Init,
            NestedContainers,
            Env,
            Secrets,
            Labels,
            Shares,
            ShareMounts,
            User,
            AdditionalGids,
            AllowRoot,
            AllowRootReason,
            TemplateId,
            ScriptOverride,
            CreatedAt,
            StartedAt,
            StoppedAt,
            RemoteDevices,
            ProjectId,
            Endpoints,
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
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "owner" => Ok(GeneratedField::Owner),
                            "name" => Ok(GeneratedField::Name),
                            "tags" => Ok(GeneratedField::Tags),
                            "state" => Ok(GeneratedField::State),
                            "image" => Ok(GeneratedField::Image),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "ip" => Ok(GeneratedField::Ip),
                            "gateway" => Ok(GeneratedField::Gateway),
                            "networkId" | "network_id" => Ok(GeneratedField::NetworkId),
                            "dns" => Ok(GeneratedField::Dns),
                            "rootSize" | "root_size" => Ok(GeneratedField::RootSize),
                            "cores" => Ok(GeneratedField::Cores),
                            "memoryMib" | "memory_mib" => Ok(GeneratedField::MemoryMib),
                            "memoryGib" | "memory_gib" => Ok(GeneratedField::MemoryGib),
                            "idleTimeoutSec" | "idle_timeout_sec" => Ok(GeneratedField::IdleTimeoutSec),
                            "maxDurationSec" | "max_duration_sec" => Ok(GeneratedField::MaxDurationSec),
                            "stoppedTtlSec" | "stopped_ttl_sec" => Ok(GeneratedField::StoppedTtlSec),
                            "stopGraceSec" | "stop_grace_sec" => Ok(GeneratedField::StopGraceSec),
                            "runsAs" | "runs_as" => Ok(GeneratedField::RunsAs),
                            "draining" => Ok(GeneratedField::Draining),
                            "drainDeadline" | "drain_deadline" => Ok(GeneratedField::DrainDeadline),
                            "stopHold" | "stop_hold" => Ok(GeneratedField::StopHold),
                            "held" => Ok(GeneratedField::Held),
                            "holdGeneration" | "hold_generation" => Ok(GeneratedField::HoldGeneration),
                            "holdId" | "hold_id" => Ok(GeneratedField::HoldId),
                            "holdReason" | "hold_reason" => Ok(GeneratedField::HoldReason),
                            "heldBy" | "held_by" => Ok(GeneratedField::HeldBy),
                            "hold" => Ok(GeneratedField::Hold),
                            "paused" => Ok(GeneratedField::Paused),
                            "lastExitCode" | "last_exit_code" => Ok(GeneratedField::LastExitCode),
                            "exitReason" | "exit_reason" => Ok(GeneratedField::ExitReason),
                            "exitDetail" | "exit_detail" => Ok(GeneratedField::ExitDetail),
                            "restartPolicy" | "restart_policy" => Ok(GeneratedField::RestartPolicy),
                            "restartStrategy" | "restart_strategy" => Ok(GeneratedField::RestartStrategy),
                            "restartMaxTries" | "restart_max_tries" => Ok(GeneratedField::RestartMaxTries),
                            "restartTries" | "restart_tries" => Ok(GeneratedField::RestartTries),
                            "restartGaveUp" | "restart_gave_up" => Ok(GeneratedField::RestartGaveUp),
                            "healthCheck" | "health_check" => Ok(GeneratedField::HealthCheck),
                            "health" => Ok(GeneratedField::Health),
                            "shell" => Ok(GeneratedField::Shell),
                            "init" => Ok(GeneratedField::Init),
                            "nestedContainers" | "nested_containers" => Ok(GeneratedField::NestedContainers),
                            "env" => Ok(GeneratedField::Env),
                            "secrets" => Ok(GeneratedField::Secrets),
                            "labels" => Ok(GeneratedField::Labels),
                            "shares" => Ok(GeneratedField::Shares),
                            "shareMounts" | "share_mounts" => Ok(GeneratedField::ShareMounts),
                            "user" => Ok(GeneratedField::User),
                            "additionalGids" | "additional_gids" => Ok(GeneratedField::AdditionalGids),
                            "allowRoot" | "allow_root" => Ok(GeneratedField::AllowRoot),
                            "allowRootReason" | "allow_root_reason" => Ok(GeneratedField::AllowRootReason),
                            "templateId" | "template_id" => Ok(GeneratedField::TemplateId),
                            "scriptOverride" | "script_override" => Ok(GeneratedField::ScriptOverride),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
                            "stoppedAt" | "stopped_at" => Ok(GeneratedField::StoppedAt),
                            "remoteDevices" | "remote_devices" => Ok(GeneratedField::RemoteDevices),
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "endpoints" => Ok(GeneratedField::Endpoints),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Vm;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.Vm")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Vm, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut node_id__ = None;
                let mut owner__ = None;
                let mut name__ = None;
                let mut tags__ = None;
                let mut state__ = None;
                let mut image__ = None;
                let mut runtime__ = None;
                let mut ip__ = None;
                let mut gateway__ = None;
                let mut network_id__ = None;
                let mut dns__ = None;
                let mut root_size__ = None;
                let mut cores__ = None;
                let mut memory_mib__ = None;
                let mut memory_gib__ = None;
                let mut idle_timeout_sec__ = None;
                let mut max_duration_sec__ = None;
                let mut stopped_ttl_sec__ = None;
                let mut stop_grace_sec__ = None;
                let mut runs_as__ = None;
                let mut draining__ = None;
                let mut drain_deadline__ = None;
                let mut stop_hold__ = None;
                let mut held__ = None;
                let mut hold_generation__ = None;
                let mut hold_id__ = None;
                let mut hold_reason__ = None;
                let mut held_by__ = None;
                let mut hold__ = None;
                let mut paused__ = None;
                let mut last_exit_code__ = None;
                let mut exit_reason__ = None;
                let mut exit_detail__ = None;
                let mut restart_policy__ = None;
                let mut restart_strategy__ = None;
                let mut restart_max_tries__ = None;
                let mut restart_tries__ = None;
                let mut restart_gave_up__ = None;
                let mut health_check__ = None;
                let mut health__ = None;
                let mut shell__ = None;
                let mut init__ = None;
                let mut nested_containers__ = None;
                let mut env__ = None;
                let mut secrets__ = None;
                let mut labels__ = None;
                let mut shares__ = None;
                let mut share_mounts__ = None;
                let mut user__ = None;
                let mut additional_gids__ = None;
                let mut allow_root__ = None;
                let mut allow_root_reason__ = None;
                let mut template_id__ = None;
                let mut script_override__ = None;
                let mut created_at__ = None;
                let mut started_at__ = None;
                let mut stopped_at__ = None;
                let mut remote_devices__ = None;
                let mut project_id__ = None;
                let mut endpoints__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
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
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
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
                        GeneratedField::Ip => {
                            if ip__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ip"));
                            }
                            ip__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Gateway => {
                            if gateway__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gateway"));
                            }
                            gateway__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NetworkId => {
                            if network_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("networkId"));
                            }
                            network_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Dns => {
                            if dns__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dns"));
                            }
                            dns__ = map_.next_value()?;
                        }
                        GeneratedField::RootSize => {
                            if root_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rootSize"));
                            }
                            root_size__ = Some(map_.next_value()?);
                        }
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
                        GeneratedField::MemoryGib => {
                            if memory_gib__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memoryGib"));
                            }
                            memory_gib__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::IdleTimeoutSec => {
                            if idle_timeout_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idleTimeoutSec"));
                            }
                            idle_timeout_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxDurationSec => {
                            if max_duration_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxDurationSec"));
                            }
                            max_duration_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::StoppedTtlSec => {
                            if stopped_ttl_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stoppedTtlSec"));
                            }
                            stopped_ttl_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::StopGraceSec => {
                            if stop_grace_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stopGraceSec"));
                            }
                            stop_grace_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RunsAs => {
                            if runs_as__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runsAs"));
                            }
                            runs_as__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Draining => {
                            if draining__.is_some() {
                                return Err(serde::de::Error::duplicate_field("draining"));
                            }
                            draining__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DrainDeadline => {
                            if drain_deadline__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drainDeadline"));
                            }
                            drain_deadline__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StopHold => {
                            if stop_hold__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stopHold"));
                            }
                            stop_hold__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Held => {
                            if held__.is_some() {
                                return Err(serde::de::Error::duplicate_field("held"));
                            }
                            held__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HoldGeneration => {
                            if hold_generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdGeneration"));
                            }
                            hold_generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HoldReason => {
                            if hold_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdReason"));
                            }
                            hold_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeldBy => {
                            if held_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("heldBy"));
                            }
                            held_by__ = Some(map_.next_value()?);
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
                        GeneratedField::LastExitCode => {
                            if last_exit_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastExitCode"));
                            }
                            last_exit_code__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ExitReason => {
                            if exit_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exitReason"));
                            }
                            exit_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExitDetail => {
                            if exit_detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exitDetail"));
                            }
                            exit_detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RestartPolicy => {
                            if restart_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartPolicy"));
                            }
                            restart_policy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RestartStrategy => {
                            if restart_strategy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartStrategy"));
                            }
                            restart_strategy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RestartMaxTries => {
                            if restart_max_tries__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartMaxTries"));
                            }
                            restart_max_tries__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RestartTries => {
                            if restart_tries__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartTries"));
                            }
                            restart_tries__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RestartGaveUp => {
                            if restart_gave_up__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartGaveUp"));
                            }
                            restart_gave_up__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HealthCheck => {
                            if health_check__.is_some() {
                                return Err(serde::de::Error::duplicate_field("healthCheck"));
                            }
                            health_check__ = map_.next_value()?;
                        }
                        GeneratedField::Health => {
                            if health__.is_some() {
                                return Err(serde::de::Error::duplicate_field("health"));
                            }
                            health__ = map_.next_value()?;
                        }
                        GeneratedField::Shell => {
                            if shell__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shell"));
                            }
                            shell__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Init => {
                            if init__.is_some() {
                                return Err(serde::de::Error::duplicate_field("init"));
                            }
                            init__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NestedContainers => {
                            if nested_containers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nestedContainers"));
                            }
                            nested_containers__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Env => {
                            if env__.is_some() {
                                return Err(serde::de::Error::duplicate_field("env"));
                            }
                            env__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Secrets => {
                            if secrets__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secrets"));
                            }
                            secrets__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Shares => {
                            if shares__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shares"));
                            }
                            shares__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ShareMounts => {
                            if share_mounts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shareMounts"));
                            }
                            share_mounts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::User => {
                            if user__.is_some() {
                                return Err(serde::de::Error::duplicate_field("user"));
                            }
                            user__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AdditionalGids => {
                            if additional_gids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("additionalGids"));
                            }
                            additional_gids__ = 
                                Some(map_.next_value::<Vec<::pbjson::private::NumberDeserialize<_>>>()?
                                    .into_iter().map(|x| x.0).collect())
                            ;
                        }
                        GeneratedField::AllowRoot => {
                            if allow_root__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowRoot"));
                            }
                            allow_root__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllowRootReason => {
                            if allow_root_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowRootReason"));
                            }
                            allow_root_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TemplateId => {
                            if template_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("templateId"));
                            }
                            template_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScriptOverride => {
                            if script_override__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scriptOverride"));
                            }
                            script_override__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartedAt => {
                            if started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startedAt"));
                            }
                            started_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StoppedAt => {
                            if stopped_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stoppedAt"));
                            }
                            stopped_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RemoteDevices => {
                            if remote_devices__.is_some() {
                                return Err(serde::de::Error::duplicate_field("remoteDevices"));
                            }
                            remote_devices__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Endpoints => {
                            if endpoints__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endpoints"));
                            }
                            endpoints__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Vm {
                    id: id__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    image: image__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    ip: ip__.unwrap_or_default(),
                    gateway: gateway__.unwrap_or_default(),
                    network_id: network_id__.unwrap_or_default(),
                    dns: dns__,
                    root_size: root_size__.unwrap_or_default(),
                    cores: cores__.unwrap_or_default(),
                    memory_mib: memory_mib__.unwrap_or_default(),
                    memory_gib: memory_gib__.unwrap_or_default(),
                    idle_timeout_sec: idle_timeout_sec__.unwrap_or_default(),
                    max_duration_sec: max_duration_sec__.unwrap_or_default(),
                    stopped_ttl_sec: stopped_ttl_sec__.unwrap_or_default(),
                    stop_grace_sec: stop_grace_sec__.unwrap_or_default(),
                    runs_as: runs_as__.unwrap_or_default(),
                    draining: draining__.unwrap_or_default(),
                    drain_deadline: drain_deadline__.unwrap_or_default(),
                    stop_hold: stop_hold__.unwrap_or_default(),
                    held: held__.unwrap_or_default(),
                    hold_generation: hold_generation__.unwrap_or_default(),
                    hold_id: hold_id__.unwrap_or_default(),
                    hold_reason: hold_reason__.unwrap_or_default(),
                    held_by: held_by__.unwrap_or_default(),
                    hold: hold__,
                    paused: paused__.unwrap_or_default(),
                    last_exit_code: last_exit_code__,
                    exit_reason: exit_reason__.unwrap_or_default(),
                    exit_detail: exit_detail__.unwrap_or_default(),
                    restart_policy: restart_policy__.unwrap_or_default(),
                    restart_strategy: restart_strategy__.unwrap_or_default(),
                    restart_max_tries: restart_max_tries__.unwrap_or_default(),
                    restart_tries: restart_tries__.unwrap_or_default(),
                    restart_gave_up: restart_gave_up__.unwrap_or_default(),
                    health_check: health_check__,
                    health: health__,
                    shell: shell__.unwrap_or_default(),
                    init: init__.unwrap_or_default(),
                    nested_containers: nested_containers__.unwrap_or_default(),
                    env: env__.unwrap_or_default(),
                    secrets: secrets__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    shares: shares__.unwrap_or_default(),
                    share_mounts: share_mounts__.unwrap_or_default(),
                    user: user__.unwrap_or_default(),
                    additional_gids: additional_gids__.unwrap_or_default(),
                    allow_root: allow_root__.unwrap_or_default(),
                    allow_root_reason: allow_root_reason__.unwrap_or_default(),
                    template_id: template_id__.unwrap_or_default(),
                    script_override: script_override__.unwrap_or_default(),
                    created_at: created_at__.unwrap_or_default(),
                    started_at: started_at__.unwrap_or_default(),
                    stopped_at: stopped_at__.unwrap_or_default(),
                    remote_devices: remote_devices__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    endpoints: endpoints__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.Vm", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmDns {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.servers.is_empty() {
            len += 1;
        }
        if !self.search.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmDns", len)?;
        if !self.servers.is_empty() {
            struct_ser.serialize_field("servers", &self.servers)?;
        }
        if !self.search.is_empty() {
            struct_ser.serialize_field("search", &self.search)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmDns {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "servers",
            "search",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Servers,
            Search,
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
                            "servers" => Ok(GeneratedField::Servers),
                            "search" => Ok(GeneratedField::Search),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmDns;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmDns")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmDns, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut servers__ = None;
                let mut search__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Servers => {
                            if servers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("servers"));
                            }
                            servers__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Search => {
                            if search__.is_some() {
                                return Err(serde::de::Error::duplicate_field("search"));
                            }
                            search__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmDns {
                    servers: servers__.unwrap_or_default(),
                    search: search__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmDns", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmEndpoint {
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
        if !self.protocol.is_empty() {
            len += 1;
        }
        if !self.roles.is_empty() {
            len += 1;
        }
        if !self.path.is_empty() {
            len += 1;
        }
        if !self.address.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmEndpoint", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.port != 0 {
            struct_ser.serialize_field("port", &self.port)?;
        }
        if !self.protocol.is_empty() {
            struct_ser.serialize_field("protocol", &self.protocol)?;
        }
        if !self.roles.is_empty() {
            struct_ser.serialize_field("roles", &self.roles)?;
        }
        if !self.path.is_empty() {
            struct_ser.serialize_field("path", &self.path)?;
        }
        if !self.address.is_empty() {
            struct_ser.serialize_field("address", &self.address)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmEndpoint {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "port",
            "protocol",
            "roles",
            "path",
            "address",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Port,
            Protocol,
            Roles,
            Path,
            Address,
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
                            "roles" => Ok(GeneratedField::Roles),
                            "path" => Ok(GeneratedField::Path),
                            "address" => Ok(GeneratedField::Address),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmEndpoint;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmEndpoint")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmEndpoint, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut port__ = None;
                let mut protocol__ = None;
                let mut roles__ = None;
                let mut path__ = None;
                let mut address__ = None;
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
                            protocol__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Roles => {
                            if roles__.is_some() {
                                return Err(serde::de::Error::duplicate_field("roles"));
                            }
                            roles__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Path => {
                            if path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("path"));
                            }
                            path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Address => {
                            if address__.is_some() {
                                return Err(serde::de::Error::duplicate_field("address"));
                            }
                            address__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmEndpoint {
                    name: name__.unwrap_or_default(),
                    port: port__.unwrap_or_default(),
                    protocol: protocol__.unwrap_or_default(),
                    roles: roles__.unwrap_or_default(),
                    path: path__.unwrap_or_default(),
                    address: address__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmEndpoint", FIELDS, GeneratedVisitor)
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
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.endpoints.is_empty() {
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
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.endpoints.is_empty() {
            struct_ser.serialize_field("endpoints", &self.endpoints)?;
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
            "project_id",
            "projectId",
            "endpoints",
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
            ProjectId,
            Endpoints,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "endpoints" => Ok(GeneratedField::Endpoints),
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
                let mut project_id__ = None;
                let mut endpoints__ = None;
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
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Endpoints => {
                            if endpoints__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endpoints"));
                            }
                            endpoints__ = Some(map_.next_value()?);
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
                    project_id: project_id__.unwrap_or_default(),
                    endpoints: endpoints__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmHealth {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.state.is_empty() {
            len += 1;
        }
        if self.restarts != 0 {
            len += 1;
        }
        if self.gave_up {
            len += 1;
        }
        if !self.last_failure.is_empty() {
            len += 1;
        }
        if !self.last_failure_at.is_empty() {
            len += 1;
        }
        if !self.last_error.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmHealth", len)?;
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if self.restarts != 0 {
            struct_ser.serialize_field("restarts", &self.restarts)?;
        }
        if self.gave_up {
            struct_ser.serialize_field("gave_up", &self.gave_up)?;
        }
        if !self.last_failure.is_empty() {
            struct_ser.serialize_field("last_failure", &self.last_failure)?;
        }
        if !self.last_failure_at.is_empty() {
            struct_ser.serialize_field("last_failure_at", &self.last_failure_at)?;
        }
        if !self.last_error.is_empty() {
            struct_ser.serialize_field("last_error", &self.last_error)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmHealth {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "state",
            "restarts",
            "gave_up",
            "gaveUp",
            "last_failure",
            "lastFailure",
            "last_failure_at",
            "lastFailureAt",
            "last_error",
            "lastError",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            State,
            Restarts,
            GaveUp,
            LastFailure,
            LastFailureAt,
            LastError,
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
                            "state" => Ok(GeneratedField::State),
                            "restarts" => Ok(GeneratedField::Restarts),
                            "gaveUp" | "gave_up" => Ok(GeneratedField::GaveUp),
                            "lastFailure" | "last_failure" => Ok(GeneratedField::LastFailure),
                            "lastFailureAt" | "last_failure_at" => Ok(GeneratedField::LastFailureAt),
                            "lastError" | "last_error" => Ok(GeneratedField::LastError),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmHealth;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmHealth")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmHealth, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut state__ = None;
                let mut restarts__ = None;
                let mut gave_up__ = None;
                let mut last_failure__ = None;
                let mut last_failure_at__ = None;
                let mut last_error__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Restarts => {
                            if restarts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restarts"));
                            }
                            restarts__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::GaveUp => {
                            if gave_up__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gaveUp"));
                            }
                            gave_up__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastFailure => {
                            if last_failure__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastFailure"));
                            }
                            last_failure__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastFailureAt => {
                            if last_failure_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastFailureAt"));
                            }
                            last_failure_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastError => {
                            if last_error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastError"));
                            }
                            last_error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmHealth {
                    state: state__.unwrap_or_default(),
                    restarts: restarts__.unwrap_or_default(),
                    gave_up: gave_up__.unwrap_or_default(),
                    last_failure: last_failure__.unwrap_or_default(),
                    last_failure_at: last_failure_at__.unwrap_or_default(),
                    last_error: last_error__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmHealth", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmHealthCheck {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.http.is_some() {
            len += 1;
        }
        if !self.command.is_empty() {
            len += 1;
        }
        if !self.failure_exit_codes.is_empty() {
            len += 1;
        }
        if self.interval_sec != 0 {
            len += 1;
        }
        if self.timeout_sec != 0 {
            len += 1;
        }
        if self.start_period_sec != 0 {
            len += 1;
        }
        if self.failure_threshold != 0 {
            len += 1;
        }
        if self.timeout_threshold_sec != 0 {
            len += 1;
        }
        if self.max_restarts != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmHealthCheck", len)?;
        if let Some(v) = self.http.as_ref() {
            struct_ser.serialize_field("http", v)?;
        }
        if !self.command.is_empty() {
            struct_ser.serialize_field("command", &self.command)?;
        }
        if !self.failure_exit_codes.is_empty() {
            struct_ser.serialize_field("failure_exit_codes", &self.failure_exit_codes)?;
        }
        if self.interval_sec != 0 {
            struct_ser.serialize_field("interval_sec", &self.interval_sec)?;
        }
        if self.timeout_sec != 0 {
            struct_ser.serialize_field("timeout_sec", &self.timeout_sec)?;
        }
        if self.start_period_sec != 0 {
            struct_ser.serialize_field("start_period_sec", &self.start_period_sec)?;
        }
        if self.failure_threshold != 0 {
            struct_ser.serialize_field("failure_threshold", &self.failure_threshold)?;
        }
        if self.timeout_threshold_sec != 0 {
            struct_ser.serialize_field("timeout_threshold_sec", &self.timeout_threshold_sec)?;
        }
        if self.max_restarts != 0 {
            struct_ser.serialize_field("max_restarts", &self.max_restarts)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmHealthCheck {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "http",
            "command",
            "failure_exit_codes",
            "failureExitCodes",
            "interval_sec",
            "intervalSec",
            "timeout_sec",
            "timeoutSec",
            "start_period_sec",
            "startPeriodSec",
            "failure_threshold",
            "failureThreshold",
            "timeout_threshold_sec",
            "timeoutThresholdSec",
            "max_restarts",
            "maxRestarts",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Http,
            Command,
            FailureExitCodes,
            IntervalSec,
            TimeoutSec,
            StartPeriodSec,
            FailureThreshold,
            TimeoutThresholdSec,
            MaxRestarts,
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
                            "http" => Ok(GeneratedField::Http),
                            "command" => Ok(GeneratedField::Command),
                            "failureExitCodes" | "failure_exit_codes" => Ok(GeneratedField::FailureExitCodes),
                            "intervalSec" | "interval_sec" => Ok(GeneratedField::IntervalSec),
                            "timeoutSec" | "timeout_sec" => Ok(GeneratedField::TimeoutSec),
                            "startPeriodSec" | "start_period_sec" => Ok(GeneratedField::StartPeriodSec),
                            "failureThreshold" | "failure_threshold" => Ok(GeneratedField::FailureThreshold),
                            "timeoutThresholdSec" | "timeout_threshold_sec" => Ok(GeneratedField::TimeoutThresholdSec),
                            "maxRestarts" | "max_restarts" => Ok(GeneratedField::MaxRestarts),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmHealthCheck;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmHealthCheck")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmHealthCheck, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut http__ = None;
                let mut command__ = None;
                let mut failure_exit_codes__ = None;
                let mut interval_sec__ = None;
                let mut timeout_sec__ = None;
                let mut start_period_sec__ = None;
                let mut failure_threshold__ = None;
                let mut timeout_threshold_sec__ = None;
                let mut max_restarts__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Http => {
                            if http__.is_some() {
                                return Err(serde::de::Error::duplicate_field("http"));
                            }
                            http__ = map_.next_value()?;
                        }
                        GeneratedField::Command => {
                            if command__.is_some() {
                                return Err(serde::de::Error::duplicate_field("command"));
                            }
                            command__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FailureExitCodes => {
                            if failure_exit_codes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("failureExitCodes"));
                            }
                            failure_exit_codes__ = 
                                Some(map_.next_value::<Vec<::pbjson::private::NumberDeserialize<_>>>()?
                                    .into_iter().map(|x| x.0).collect())
                            ;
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
                        GeneratedField::StartPeriodSec => {
                            if start_period_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startPeriodSec"));
                            }
                            start_period_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::FailureThreshold => {
                            if failure_threshold__.is_some() {
                                return Err(serde::de::Error::duplicate_field("failureThreshold"));
                            }
                            failure_threshold__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TimeoutThresholdSec => {
                            if timeout_threshold_sec__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timeoutThresholdSec"));
                            }
                            timeout_threshold_sec__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxRestarts => {
                            if max_restarts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxRestarts"));
                            }
                            max_restarts__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmHealthCheck {
                    http: http__,
                    command: command__.unwrap_or_default(),
                    failure_exit_codes: failure_exit_codes__.unwrap_or_default(),
                    interval_sec: interval_sec__.unwrap_or_default(),
                    timeout_sec: timeout_sec__.unwrap_or_default(),
                    start_period_sec: start_period_sec__.unwrap_or_default(),
                    failure_threshold: failure_threshold__.unwrap_or_default(),
                    timeout_threshold_sec: timeout_threshold_sec__.unwrap_or_default(),
                    max_restarts: max_restarts__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmHealthCheck", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmHeartbeat {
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
        if !self.last_activity.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmHeartbeat", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.last_activity.is_empty() {
            struct_ser.serialize_field("last_activity", &self.last_activity)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmHeartbeat {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "last_activity",
            "lastActivity",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            LastActivity,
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
                            "lastActivity" | "last_activity" => Ok(GeneratedField::LastActivity),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmHeartbeat;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmHeartbeat")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmHeartbeat, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut last_activity__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastActivity => {
                            if last_activity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastActivity"));
                            }
                            last_activity__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmHeartbeat {
                    id: id__.unwrap_or_default(),
                    last_activity: last_activity__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmHeartbeat", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for VmHttpHealthCheck {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.port != 0 {
            len += 1;
        }
        if !self.path.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmHttpHealthCheck", len)?;
        if self.port != 0 {
            struct_ser.serialize_field("port", &self.port)?;
        }
        if !self.path.is_empty() {
            struct_ser.serialize_field("path", &self.path)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmHttpHealthCheck {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "port",
            "path",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Port,
            Path,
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
                            "port" => Ok(GeneratedField::Port),
                            "path" => Ok(GeneratedField::Path),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmHttpHealthCheck;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmHttpHealthCheck")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmHttpHealthCheck, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut port__ = None;
                let mut path__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Port => {
                            if port__.is_some() {
                                return Err(serde::de::Error::duplicate_field("port"));
                            }
                            port__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Path => {
                            if path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("path"));
                            }
                            path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmHttpHealthCheck {
                    port: port__.unwrap_or_default(),
                    path: path__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmHttpHealthCheck", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmLogEvent {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.vm_id.is_empty() {
            len += 1;
        }
        if !self.line.is_empty() {
            len += 1;
        }
        if self.partial {
            len += 1;
        }
        if !self.stream.is_empty() {
            len += 1;
        }
        if self.time.is_some() {
            len += 1;
        }
        if self.offset != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmLogEvent", len)?;
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        if !self.line.is_empty() {
            struct_ser.serialize_field("line", &self.line)?;
        }
        if self.partial {
            struct_ser.serialize_field("partial", &self.partial)?;
        }
        if !self.stream.is_empty() {
            struct_ser.serialize_field("stream", &self.stream)?;
        }
        if let Some(v) = self.time.as_ref() {
            struct_ser.serialize_field("time", v)?;
        }
        if self.offset != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("offset", ToString::to_string(&self.offset).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmLogEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "vm_id",
            "vmId",
            "line",
            "partial",
            "stream",
            "time",
            "offset",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            VmId,
            Line,
            Partial,
            Stream,
            Time,
            Offset,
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
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            "line" => Ok(GeneratedField::Line),
                            "partial" => Ok(GeneratedField::Partial),
                            "stream" => Ok(GeneratedField::Stream),
                            "time" => Ok(GeneratedField::Time),
                            "offset" => Ok(GeneratedField::Offset),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmLogEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmLogEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmLogEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut vm_id__ = None;
                let mut line__ = None;
                let mut partial__ = None;
                let mut stream__ = None;
                let mut time__ = None;
                let mut offset__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Line => {
                            if line__.is_some() {
                                return Err(serde::de::Error::duplicate_field("line"));
                            }
                            line__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Partial => {
                            if partial__.is_some() {
                                return Err(serde::de::Error::duplicate_field("partial"));
                            }
                            partial__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Stream => {
                            if stream__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stream"));
                            }
                            stream__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Time => {
                            if time__.is_some() {
                                return Err(serde::de::Error::duplicate_field("time"));
                            }
                            time__ = map_.next_value()?;
                        }
                        GeneratedField::Offset => {
                            if offset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("offset"));
                            }
                            offset__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmLogEvent {
                    vm_id: vm_id__.unwrap_or_default(),
                    line: line__.unwrap_or_default(),
                    partial: partial__.unwrap_or_default(),
                    stream: stream__.unwrap_or_default(),
                    time: time__,
                    offset: offset__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmLogEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmOperationStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.status.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmOperationStatus", len)?;
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmOperationStatus {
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
            type Value = VmOperationStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmOperationStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmOperationStatus, V::Error>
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
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmOperationStatus {
                    status: status__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmOperationStatus", FIELDS, GeneratedVisitor)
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
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.endpoints.is_empty() {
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
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.endpoints.is_empty() {
            struct_ser.serialize_field("endpoints", &self.endpoints)?;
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
            "project_id",
            "projectId",
            "endpoints",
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
            ProjectId,
            Endpoints,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "endpoints" => Ok(GeneratedField::Endpoints),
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
                let mut project_id__ = None;
                let mut endpoints__ = None;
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
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Endpoints => {
                            if endpoints__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endpoints"));
                            }
                            endpoints__ = Some(map_.next_value()?);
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
                    project_id: project_id__.unwrap_or_default(),
                    endpoints: endpoints__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmSecretFile {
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
        if !self.content_b64.is_empty() {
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
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmSecretFile", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.content_b64.is_empty() {
            struct_ser.serialize_field("content_b64", &self.content_b64)?;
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
impl<'de> serde::Deserialize<'de> for VmSecretFile {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "content_b64",
            "contentB64",
            "mode",
            "uid",
            "gid",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            ContentB64,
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
                            "name" => Ok(GeneratedField::Name),
                            "contentB64" | "content_b64" => Ok(GeneratedField::ContentB64),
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
            type Value = VmSecretFile;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmSecretFile")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmSecretFile, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut content_b64__ = None;
                let mut mode__ = None;
                let mut uid__ = None;
                let mut gid__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContentB64 => {
                            if content_b64__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contentB64"));
                            }
                            content_b64__ = Some(map_.next_value()?);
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
                Ok(VmSecretFile {
                    name: name__.unwrap_or_default(),
                    content_b64: content_b64__.unwrap_or_default(),
                    mode: mode__.unwrap_or_default(),
                    uid: uid__.unwrap_or_default(),
                    gid: gid__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmSecretFile", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmSecretInfo {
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
        if self.mode != 0 {
            len += 1;
        }
        if self.uid != 0 {
            len += 1;
        }
        if self.gid != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmSecretInfo", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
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
impl<'de> serde::Deserialize<'de> for VmSecretInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "mode",
            "uid",
            "gid",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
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
                            "name" => Ok(GeneratedField::Name),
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
            type Value = VmSecretInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmSecretInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmSecretInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut mode__ = None;
                let mut uid__ = None;
                let mut gid__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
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
                Ok(VmSecretInfo {
                    name: name__.unwrap_or_default(),
                    mode: mode__.unwrap_or_default(),
                    uid: uid__.unwrap_or_default(),
                    gid: gid__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmSecretInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmShareMount {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.entry.is_empty() {
            len += 1;
        }
        if !self.container_path.is_empty() {
            len += 1;
        }
        if self.writable {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmShareMount", len)?;
        if !self.entry.is_empty() {
            struct_ser.serialize_field("entry", &self.entry)?;
        }
        if !self.container_path.is_empty() {
            struct_ser.serialize_field("container_path", &self.container_path)?;
        }
        if self.writable {
            struct_ser.serialize_field("writable", &self.writable)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmShareMount {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "entry",
            "container_path",
            "containerPath",
            "writable",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Entry,
            ContainerPath,
            Writable,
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
                            "entry" => Ok(GeneratedField::Entry),
                            "containerPath" | "container_path" => Ok(GeneratedField::ContainerPath),
                            "writable" => Ok(GeneratedField::Writable),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmShareMount;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmShareMount")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmShareMount, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut entry__ = None;
                let mut container_path__ = None;
                let mut writable__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Entry => {
                            if entry__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entry"));
                            }
                            entry__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContainerPath => {
                            if container_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("containerPath"));
                            }
                            container_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Writable => {
                            if writable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("writable"));
                            }
                            writable__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmShareMount {
                    entry: entry__.unwrap_or_default(),
                    container_path: container_path__.unwrap_or_default(),
                    writable: writable__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmShareMount", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmSnapshot {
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
        if !self.vm_id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.created_at.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VmSnapshot", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.created_at.is_empty() {
            struct_ser.serialize_field("created_at", &self.created_at)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmSnapshot {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "vm_id",
            "vmId",
            "name",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            VmId,
            Name,
            CreatedAt,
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
                            "vmId" | "vm_id" => Ok(GeneratedField::VmId),
                            "name" => Ok(GeneratedField::Name),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmSnapshot;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VmSnapshot")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmSnapshot, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut vm_id__ = None;
                let mut name__ = None;
                let mut created_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VmId => {
                            if vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmId"));
                            }
                            vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmSnapshot {
                    id: id__.unwrap_or_default(),
                    vm_id: vm_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    created_at: created_at__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VmSnapshot", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VpnStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.provider.is_empty() {
            len += 1;
        }
        if self.connected {
            len += 1;
        }
        if !self.interface.is_empty() {
            len += 1;
        }
        if !self.node_ip.is_empty() {
            len += 1;
        }
        if !self.advertised_routes.is_empty() {
            len += 1;
        }
        if !self.detail.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.nexus.v1.VpnStatus", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if self.connected {
            struct_ser.serialize_field("connected", &self.connected)?;
        }
        if !self.interface.is_empty() {
            struct_ser.serialize_field("interface", &self.interface)?;
        }
        if !self.node_ip.is_empty() {
            struct_ser.serialize_field("node_ip", &self.node_ip)?;
        }
        if !self.advertised_routes.is_empty() {
            struct_ser.serialize_field("advertised_routes", &self.advertised_routes)?;
        }
        if !self.detail.is_empty() {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VpnStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "connected",
            "interface",
            "node_ip",
            "nodeIp",
            "advertised_routes",
            "advertisedRoutes",
            "detail",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            Connected,
            Interface,
            NodeIp,
            AdvertisedRoutes,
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
                            "provider" => Ok(GeneratedField::Provider),
                            "connected" => Ok(GeneratedField::Connected),
                            "interface" => Ok(GeneratedField::Interface),
                            "nodeIp" | "node_ip" => Ok(GeneratedField::NodeIp),
                            "advertisedRoutes" | "advertised_routes" => Ok(GeneratedField::AdvertisedRoutes),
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
            type Value = VpnStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.nexus.v1.VpnStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VpnStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut connected__ = None;
                let mut interface__ = None;
                let mut node_ip__ = None;
                let mut advertised_routes__ = None;
                let mut detail__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Connected => {
                            if connected__.is_some() {
                                return Err(serde::de::Error::duplicate_field("connected"));
                            }
                            connected__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interface => {
                            if interface__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interface"));
                            }
                            interface__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeIp => {
                            if node_ip__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeIp"));
                            }
                            node_ip__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AdvertisedRoutes => {
                            if advertised_routes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("advertisedRoutes"));
                            }
                            advertised_routes__ = Some(map_.next_value()?);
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
                Ok(VpnStatus {
                    provider: provider__.unwrap_or_default(),
                    connected: connected__.unwrap_or_default(),
                    interface: interface__.unwrap_or_default(),
                    node_ip: node_ip__.unwrap_or_default(),
                    advertised_routes: advertised_routes__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.nexus.v1.VpnStatus", FIELDS, GeneratedVisitor)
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
