// @generated
impl serde::Serialize for AcceptAppStateInvitationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.invitation_id.is_empty() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AcceptAppStateInvitationRequest", len)?;
        if !self.invitation_id.is_empty() {
            struct_ser.serialize_field("invitation_id", &self.invitation_id)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AcceptAppStateInvitationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "invitation_id",
            "invitationId",
            "label",
            "idempotency_key",
            "idempotencyKey",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InvitationId,
            Label,
            IdempotencyKey,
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
                            "invitationId" | "invitation_id" => Ok(GeneratedField::InvitationId),
                            "label" => Ok(GeneratedField::Label),
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AcceptAppStateInvitationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AcceptAppStateInvitationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AcceptAppStateInvitationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut invitation_id__ = None;
                let mut label__ = None;
                let mut idempotency_key__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InvitationId => {
                            if invitation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("invitationId"));
                            }
                            invitation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AcceptAppStateInvitationRequest {
                    invitation_id: invitation_id__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AcceptAppStateInvitationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AcceptAppStateInvitationResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.slot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AcceptAppStateInvitationResponse", len)?;
        if let Some(v) = self.slot.as_ref() {
            struct_ser.serialize_field("slot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AcceptAppStateInvitationResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "slot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Slot,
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
                            "slot" => Ok(GeneratedField::Slot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AcceptAppStateInvitationResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AcceptAppStateInvitationResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AcceptAppStateInvitationResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut slot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Slot => {
                            if slot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slot"));
                            }
                            slot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AcceptAppStateInvitationResponse {
                    slot: slot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AcceptAppStateInvitationResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ApiError {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.error.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.head_sha.is_empty() {
            len += 1;
        }
        if !self.merge_sha.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ApiError", len)?;
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.head_sha.is_empty() {
            struct_ser.serialize_field("head_sha", &self.head_sha)?;
        }
        if !self.merge_sha.is_empty() {
            struct_ser.serialize_field("merge_sha", &self.merge_sha)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ApiError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "error",
            "code",
            "head_sha",
            "headSha",
            "merge_sha",
            "mergeSha",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Error,
            Code,
            HeadSha,
            MergeSha,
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
                            "error" => Ok(GeneratedField::Error),
                            "code" => Ok(GeneratedField::Code),
                            "headSha" | "head_sha" => Ok(GeneratedField::HeadSha),
                            "mergeSha" | "merge_sha" => Ok(GeneratedField::MergeSha),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ApiError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ApiError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ApiError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut error__ = None;
                let mut code__ = None;
                let mut head_sha__ = None;
                let mut merge_sha__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeadSha => {
                            if head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headSha"));
                            }
                            head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MergeSha => {
                            if merge_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeSha"));
                            }
                            merge_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ApiError {
                    error: error__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    head_sha: head_sha__.unwrap_or_default(),
                    merge_sha: merge_sha__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ApiError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateBuild {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        if !self.bundle_digest.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateBuild", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        if !self.bundle_digest.is_empty() {
            struct_ser.serialize_field("bundle_digest", &self.bundle_digest)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateBuild {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "app_id",
            "appId",
            "bundle_digest",
            "bundleDigest",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            AppId,
            BundleDigest,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
                            "bundleDigest" | "bundle_digest" => Ok(GeneratedField::BundleDigest),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppStateBuild;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateBuild")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateBuild, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut app_id__ = None;
                let mut bundle_digest__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BundleDigest => {
                            if bundle_digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bundleDigest"));
                            }
                            bundle_digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppStateBuild {
                    project_id: project_id__.unwrap_or_default(),
                    app_id: app_id__.unwrap_or_default(),
                    bundle_digest: bundle_digest__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateBuild", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateConflict {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.snapshot_id.is_empty() {
            len += 1;
        }
        if self.current_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateConflict", len)?;
        if !self.snapshot_id.is_empty() {
            struct_ser.serialize_field("snapshot_id", &self.snapshot_id)?;
        }
        if self.current_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("current_revision", ToString::to_string(&self.current_revision).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateConflict {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshot_id",
            "snapshotId",
            "current_revision",
            "currentRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SnapshotId,
            CurrentRevision,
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
                            "snapshotId" | "snapshot_id" => Ok(GeneratedField::SnapshotId),
                            "currentRevision" | "current_revision" => Ok(GeneratedField::CurrentRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppStateConflict;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateConflict")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateConflict, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshot_id__ = None;
                let mut current_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SnapshotId => {
                            if snapshot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotId"));
                            }
                            snapshot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentRevision => {
                            if current_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentRevision"));
                            }
                            current_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppStateConflict {
                    snapshot_id: snapshot_id__.unwrap_or_default(),
                    current_revision: current_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateConflict", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateError {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.message.is_empty() {
            len += 1;
        }
        if self.conflict.is_some() {
            len += 1;
        }
        if self.retry_after_seconds != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateError", len)?;
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if let Some(v) = self.conflict.as_ref() {
            struct_ser.serialize_field("conflict", v)?;
        }
        if self.retry_after_seconds != 0 {
            struct_ser.serialize_field("retry_after_seconds", &self.retry_after_seconds)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "message",
            "conflict",
            "retry_after_seconds",
            "retryAfterSeconds",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            Message,
            Conflict,
            RetryAfterSeconds,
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
                            "conflict" => Ok(GeneratedField::Conflict),
                            "retryAfterSeconds" | "retry_after_seconds" => Ok(GeneratedField::RetryAfterSeconds),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppStateError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut message__ = None;
                let mut conflict__ = None;
                let mut retry_after_seconds__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Conflict => {
                            if conflict__.is_some() {
                                return Err(serde::de::Error::duplicate_field("conflict"));
                            }
                            conflict__ = map_.next_value()?;
                        }
                        GeneratedField::RetryAfterSeconds => {
                            if retry_after_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("retryAfterSeconds"));
                            }
                            retry_after_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppStateError {
                    code: code__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    conflict: conflict__,
                    retry_after_seconds: retry_after_seconds__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateFile {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.path.is_empty() {
            len += 1;
        }
        if !self.sha256.is_empty() {
            len += 1;
        }
        if self.size != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateFile", len)?;
        if !self.path.is_empty() {
            struct_ser.serialize_field("path", &self.path)?;
        }
        if !self.sha256.is_empty() {
            struct_ser.serialize_field("sha256", &self.sha256)?;
        }
        if self.size != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size", ToString::to_string(&self.size).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateFile {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "path",
            "sha256",
            "size",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Path,
            Sha256,
            Size,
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
                            "path" => Ok(GeneratedField::Path),
                            "sha256" => Ok(GeneratedField::Sha256),
                            "size" => Ok(GeneratedField::Size),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppStateFile;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateFile")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateFile, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut path__ = None;
                let mut sha256__ = None;
                let mut size__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Path => {
                            if path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("path"));
                            }
                            path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sha256 => {
                            if sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha256"));
                            }
                            sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Size => {
                            if size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("size"));
                            }
                            size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppStateFile {
                    path: path__.unwrap_or_default(),
                    sha256: sha256__.unwrap_or_default(),
                    size: size__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateFile", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateGrant {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.user_id.is_empty() {
            len += 1;
        }
        if self.build.is_some() {
            len += 1;
        }
        if !self.slot_id.is_empty() {
            len += 1;
        }
        if !self.host.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateGrant", len)?;
        if !self.user_id.is_empty() {
            struct_ser.serialize_field("user_id", &self.user_id)?;
        }
        if let Some(v) = self.build.as_ref() {
            struct_ser.serialize_field("build", v)?;
        }
        if !self.slot_id.is_empty() {
            struct_ser.serialize_field("slot_id", &self.slot_id)?;
        }
        if !self.host.is_empty() {
            struct_ser.serialize_field("host", &self.host)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateGrant {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "user_id",
            "userId",
            "build",
            "slot_id",
            "slotId",
            "host",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UserId,
            Build,
            SlotId,
            Host,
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
                            "userId" | "user_id" => Ok(GeneratedField::UserId),
                            "build" => Ok(GeneratedField::Build),
                            "slotId" | "slot_id" => Ok(GeneratedField::SlotId),
                            "host" => Ok(GeneratedField::Host),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppStateGrant;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateGrant")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateGrant, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut user_id__ = None;
                let mut build__ = None;
                let mut slot_id__ = None;
                let mut host__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UserId => {
                            if user_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("userId"));
                            }
                            user_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Build => {
                            if build__.is_some() {
                                return Err(serde::de::Error::duplicate_field("build"));
                            }
                            build__ = map_.next_value()?;
                        }
                        GeneratedField::SlotId => {
                            if slot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slotId"));
                            }
                            slot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Host => {
                            if host__.is_some() {
                                return Err(serde::de::Error::duplicate_field("host"));
                            }
                            host__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppStateGrant {
                    user_id: user_id__.unwrap_or_default(),
                    build: build__,
                    slot_id: slot_id__.unwrap_or_default(),
                    host: host__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateGrant", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateInvitation {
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
        if self.sender.is_some() {
            len += 1;
        }
        if self.recipient.is_some() {
            len += 1;
        }
        if !self.snapshot_id.is_empty() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        if self.source_build.is_some() {
            len += 1;
        }
        if self.destination_build.is_some() {
            len += 1;
        }
        if self.size != 0 {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateInvitation", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.recipient.as_ref() {
            struct_ser.serialize_field("recipient", v)?;
        }
        if !self.snapshot_id.is_empty() {
            struct_ser.serialize_field("snapshot_id", &self.snapshot_id)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if let Some(v) = self.source_build.as_ref() {
            struct_ser.serialize_field("source_build", v)?;
        }
        if let Some(v) = self.destination_build.as_ref() {
            struct_ser.serialize_field("destination_build", v)?;
        }
        if self.size != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size", ToString::to_string(&self.size).as_str())?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateInvitation {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "sender",
            "recipient",
            "snapshot_id",
            "snapshotId",
            "label",
            "source_build",
            "sourceBuild",
            "destination_build",
            "destinationBuild",
            "size",
            "state",
            "created_at",
            "createdAt",
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Sender,
            Recipient,
            SnapshotId,
            Label,
            SourceBuild,
            DestinationBuild,
            Size,
            State,
            CreatedAt,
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
                            "id" => Ok(GeneratedField::Id),
                            "sender" => Ok(GeneratedField::Sender),
                            "recipient" => Ok(GeneratedField::Recipient),
                            "snapshotId" | "snapshot_id" => Ok(GeneratedField::SnapshotId),
                            "label" => Ok(GeneratedField::Label),
                            "sourceBuild" | "source_build" => Ok(GeneratedField::SourceBuild),
                            "destinationBuild" | "destination_build" => Ok(GeneratedField::DestinationBuild),
                            "size" => Ok(GeneratedField::Size),
                            "state" => Ok(GeneratedField::State),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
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
            type Value = AppStateInvitation;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateInvitation")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateInvitation, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut sender__ = None;
                let mut recipient__ = None;
                let mut snapshot_id__ = None;
                let mut label__ = None;
                let mut source_build__ = None;
                let mut destination_build__ = None;
                let mut size__ = None;
                let mut state__ = None;
                let mut created_at__ = None;
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Recipient => {
                            if recipient__.is_some() {
                                return Err(serde::de::Error::duplicate_field("recipient"));
                            }
                            recipient__ = map_.next_value()?;
                        }
                        GeneratedField::SnapshotId => {
                            if snapshot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotId"));
                            }
                            snapshot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourceBuild => {
                            if source_build__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceBuild"));
                            }
                            source_build__ = map_.next_value()?;
                        }
                        GeneratedField::DestinationBuild => {
                            if destination_build__.is_some() {
                                return Err(serde::de::Error::duplicate_field("destinationBuild"));
                            }
                            destination_build__ = map_.next_value()?;
                        }
                        GeneratedField::Size => {
                            if size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("size"));
                            }
                            size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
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
                Ok(AppStateInvitation {
                    id: id__.unwrap_or_default(),
                    sender: sender__,
                    recipient: recipient__,
                    snapshot_id: snapshot_id__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                    source_build: source_build__,
                    destination_build: destination_build__,
                    size: size__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    created_at: created_at__,
                    expires_at: expires_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateInvitation", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateOrigin {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.slot_id.is_empty() {
            len += 1;
        }
        if self.build.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateOrigin", len)?;
        if !self.slot_id.is_empty() {
            struct_ser.serialize_field("slot_id", &self.slot_id)?;
        }
        if let Some(v) = self.build.as_ref() {
            struct_ser.serialize_field("build", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateOrigin {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "slot_id",
            "slotId",
            "build",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SlotId,
            Build,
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
                            "slotId" | "slot_id" => Ok(GeneratedField::SlotId),
                            "build" => Ok(GeneratedField::Build),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppStateOrigin;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateOrigin")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateOrigin, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut slot_id__ = None;
                let mut build__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SlotId => {
                            if slot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slotId"));
                            }
                            slot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Build => {
                            if build__.is_some() {
                                return Err(serde::de::Error::duplicate_field("build"));
                            }
                            build__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppStateOrigin {
                    slot_id: slot_id__.unwrap_or_default(),
                    build: build__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateOrigin", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateSlot {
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
        if self.build.is_some() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.current_revision != 0 {
            len += 1;
        }
        if self.forked_from.is_some() {
            len += 1;
        }
        if self.shared_by.is_some() {
            len += 1;
        }
        if self.conflict_count != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateSlot", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if let Some(v) = self.build.as_ref() {
            struct_ser.serialize_field("build", v)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if self.current_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("current_revision", ToString::to_string(&self.current_revision).as_str())?;
        }
        if let Some(v) = self.forked_from.as_ref() {
            struct_ser.serialize_field("forked_from", v)?;
        }
        if let Some(v) = self.shared_by.as_ref() {
            struct_ser.serialize_field("shared_by", v)?;
        }
        if self.conflict_count != 0 {
            struct_ser.serialize_field("conflict_count", &self.conflict_count)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateSlot {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "build",
            "label",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "current_revision",
            "currentRevision",
            "forked_from",
            "forkedFrom",
            "shared_by",
            "sharedBy",
            "conflict_count",
            "conflictCount",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Build,
            Label,
            CreatedAt,
            UpdatedAt,
            CurrentRevision,
            ForkedFrom,
            SharedBy,
            ConflictCount,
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
                            "build" => Ok(GeneratedField::Build),
                            "label" => Ok(GeneratedField::Label),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "currentRevision" | "current_revision" => Ok(GeneratedField::CurrentRevision),
                            "forkedFrom" | "forked_from" => Ok(GeneratedField::ForkedFrom),
                            "sharedBy" | "shared_by" => Ok(GeneratedField::SharedBy),
                            "conflictCount" | "conflict_count" => Ok(GeneratedField::ConflictCount),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppStateSlot;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateSlot")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateSlot, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut build__ = None;
                let mut label__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut current_revision__ = None;
                let mut forked_from__ = None;
                let mut shared_by__ = None;
                let mut conflict_count__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Build => {
                            if build__.is_some() {
                                return Err(serde::de::Error::duplicate_field("build"));
                            }
                            build__ = map_.next_value()?;
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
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
                        GeneratedField::CurrentRevision => {
                            if current_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentRevision"));
                            }
                            current_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ForkedFrom => {
                            if forked_from__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forkedFrom"));
                            }
                            forked_from__ = map_.next_value()?;
                        }
                        GeneratedField::SharedBy => {
                            if shared_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sharedBy"));
                            }
                            shared_by__ = map_.next_value()?;
                        }
                        GeneratedField::ConflictCount => {
                            if conflict_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("conflictCount"));
                            }
                            conflict_count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppStateSlot {
                    id: id__.unwrap_or_default(),
                    build: build__,
                    label: label__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    current_revision: current_revision__.unwrap_or_default(),
                    forked_from: forked_from__,
                    shared_by: shared_by__,
                    conflict_count: conflict_count__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateSlot", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateSnapshot {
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
        if !self.slot_id.is_empty() {
            len += 1;
        }
        if self.revision != 0 {
            len += 1;
        }
        if !self.files.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.conflict {
            len += 1;
        }
        if self.base_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateSnapshot", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.slot_id.is_empty() {
            struct_ser.serialize_field("slot_id", &self.slot_id)?;
        }
        if self.revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("revision", ToString::to_string(&self.revision).as_str())?;
        }
        if !self.files.is_empty() {
            struct_ser.serialize_field("files", &self.files)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if self.conflict {
            struct_ser.serialize_field("conflict", &self.conflict)?;
        }
        if self.base_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("base_revision", ToString::to_string(&self.base_revision).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateSnapshot {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "slot_id",
            "slotId",
            "revision",
            "files",
            "created_at",
            "createdAt",
            "conflict",
            "base_revision",
            "baseRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            SlotId,
            Revision,
            Files,
            CreatedAt,
            Conflict,
            BaseRevision,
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
                            "slotId" | "slot_id" => Ok(GeneratedField::SlotId),
                            "revision" => Ok(GeneratedField::Revision),
                            "files" => Ok(GeneratedField::Files),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "conflict" => Ok(GeneratedField::Conflict),
                            "baseRevision" | "base_revision" => Ok(GeneratedField::BaseRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppStateSnapshot;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateSnapshot")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateSnapshot, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut slot_id__ = None;
                let mut revision__ = None;
                let mut files__ = None;
                let mut created_at__ = None;
                let mut conflict__ = None;
                let mut base_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SlotId => {
                            if slot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slotId"));
                            }
                            slot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Revision => {
                            if revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revision"));
                            }
                            revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Files => {
                            if files__.is_some() {
                                return Err(serde::de::Error::duplicate_field("files"));
                            }
                            files__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::Conflict => {
                            if conflict__.is_some() {
                                return Err(serde::de::Error::duplicate_field("conflict"));
                            }
                            conflict__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BaseRevision => {
                            if base_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("baseRevision"));
                            }
                            base_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppStateSnapshot {
                    id: id__.unwrap_or_default(),
                    slot_id: slot_id__.unwrap_or_default(),
                    revision: revision__.unwrap_or_default(),
                    files: files__.unwrap_or_default(),
                    created_at: created_at__,
                    conflict: conflict__.unwrap_or_default(),
                    base_revision: base_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateSnapshot", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppStateUser {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.user_id.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.AppStateUser", len)?;
        if !self.user_id.is_empty() {
            struct_ser.serialize_field("user_id", &self.user_id)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppStateUser {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "user_id",
            "userId",
            "display_name",
            "displayName",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UserId,
            DisplayName,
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
                            "userId" | "user_id" => Ok(GeneratedField::UserId),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppStateUser;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.AppStateUser")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppStateUser, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut user_id__ = None;
                let mut display_name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UserId => {
                            if user_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("userId"));
                            }
                            user_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppStateUser {
                    user_id: user_id__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.AppStateUser", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for BeginAppStateWriteRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.grant.is_some() {
            len += 1;
        }
        if self.expected_revision.is_some() {
            len += 1;
        }
        if !self.files.is_empty() {
            len += 1;
        }
        if !self.idempotency_key.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.BeginAppStateWriteRequest", len)?;
        if let Some(v) = self.grant.as_ref() {
            struct_ser.serialize_field("grant", v)?;
        }
        if let Some(v) = self.expected_revision.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_revision", ToString::to_string(&v).as_str())?;
        }
        if !self.files.is_empty() {
            struct_ser.serialize_field("files", &self.files)?;
        }
        if !self.idempotency_key.is_empty() {
            struct_ser.serialize_field("idempotency_key", &self.idempotency_key)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for BeginAppStateWriteRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "grant",
            "expected_revision",
            "expectedRevision",
            "files",
            "idempotency_key",
            "idempotencyKey",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Grant,
            ExpectedRevision,
            Files,
            IdempotencyKey,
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
                            "grant" => Ok(GeneratedField::Grant),
                            "expectedRevision" | "expected_revision" => Ok(GeneratedField::ExpectedRevision),
                            "files" => Ok(GeneratedField::Files),
                            "idempotencyKey" | "idempotency_key" => Ok(GeneratedField::IdempotencyKey),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = BeginAppStateWriteRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.BeginAppStateWriteRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<BeginAppStateWriteRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut grant__ = None;
                let mut expected_revision__ = None;
                let mut files__ = None;
                let mut idempotency_key__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Grant => {
                            if grant__.is_some() {
                                return Err(serde::de::Error::duplicate_field("grant"));
                            }
                            grant__ = map_.next_value()?;
                        }
                        GeneratedField::ExpectedRevision => {
                            if expected_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedRevision"));
                            }
                            expected_revision__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Files => {
                            if files__.is_some() {
                                return Err(serde::de::Error::duplicate_field("files"));
                            }
                            files__ = Some(map_.next_value()?);
                        }
                        GeneratedField::IdempotencyKey => {
                            if idempotency_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("idempotencyKey"));
                            }
                            idempotency_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(BeginAppStateWriteRequest {
                    grant: grant__,
                    expected_revision: expected_revision__,
                    files: files__.unwrap_or_default(),
                    idempotency_key: idempotency_key__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.BeginAppStateWriteRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for BeginAppStateWriteResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.write_id.is_empty() {
            len += 1;
        }
        if !self.missing_sha256.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        if self.snapshot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.BeginAppStateWriteResponse", len)?;
        if !self.write_id.is_empty() {
            struct_ser.serialize_field("write_id", &self.write_id)?;
        }
        if !self.missing_sha256.is_empty() {
            struct_ser.serialize_field("missing_sha256", &self.missing_sha256)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        if let Some(v) = self.snapshot.as_ref() {
            struct_ser.serialize_field("snapshot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for BeginAppStateWriteResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "write_id",
            "writeId",
            "missing_sha256",
            "missingSha256",
            "expires_at",
            "expiresAt",
            "snapshot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            WriteId,
            MissingSha256,
            ExpiresAt,
            Snapshot,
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
                            "writeId" | "write_id" => Ok(GeneratedField::WriteId),
                            "missingSha256" | "missing_sha256" => Ok(GeneratedField::MissingSha256),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "snapshot" => Ok(GeneratedField::Snapshot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = BeginAppStateWriteResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.BeginAppStateWriteResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<BeginAppStateWriteResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut write_id__ = None;
                let mut missing_sha256__ = None;
                let mut expires_at__ = None;
                let mut snapshot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::WriteId => {
                            if write_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("writeId"));
                            }
                            write_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MissingSha256 => {
                            if missing_sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("missingSha256"));
                            }
                            missing_sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::Snapshot => {
                            if snapshot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshot"));
                            }
                            snapshot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(BeginAppStateWriteResponse {
                    write_id: write_id__.unwrap_or_default(),
                    missing_sha256: missing_sha256__.unwrap_or_default(),
                    expires_at: expires_at__,
                    snapshot: snapshot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.BeginAppStateWriteResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for BeginWebBundleUploadRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.game_id.is_empty() {
            len += 1;
        }
        if !self.source_sha.is_empty() {
            len += 1;
        }
        if !self.job_id.is_empty() {
            len += 1;
        }
        if self.manifest.is_some() {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        if self.owner.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.BeginWebBundleUploadRequest", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.game_id.is_empty() {
            struct_ser.serialize_field("game_id", &self.game_id)?;
        }
        if !self.source_sha.is_empty() {
            struct_ser.serialize_field("source_sha", &self.source_sha)?;
        }
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if let Some(v) = self.manifest.as_ref() {
            struct_ser.serialize_field("manifest", v)?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        if let Some(v) = self.owner.as_ref() {
            struct_ser.serialize_field("owner", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for BeginWebBundleUploadRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "game_id",
            "gameId",
            "source_sha",
            "sourceSha",
            "job_id",
            "jobId",
            "manifest",
            "app_id",
            "appId",
            "owner",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            GameId,
            SourceSha,
            JobId,
            Manifest,
            AppId,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "gameId" | "game_id" => Ok(GeneratedField::GameId),
                            "sourceSha" | "source_sha" => Ok(GeneratedField::SourceSha),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "manifest" => Ok(GeneratedField::Manifest),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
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
            type Value = BeginWebBundleUploadRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.BeginWebBundleUploadRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<BeginWebBundleUploadRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut game_id__ = None;
                let mut source_sha__ = None;
                let mut job_id__ = None;
                let mut manifest__ = None;
                let mut app_id__ = None;
                let mut owner__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::SourceSha => {
                            if source_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceSha"));
                            }
                            source_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Manifest => {
                            if manifest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("manifest"));
                            }
                            manifest__ = map_.next_value()?;
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(BeginWebBundleUploadRequest {
                    project_id: project_id__.unwrap_or_default(),
                    game_id: game_id__.unwrap_or_default(),
                    source_sha: source_sha__.unwrap_or_default(),
                    job_id: job_id__.unwrap_or_default(),
                    manifest: manifest__,
                    app_id: app_id__.unwrap_or_default(),
                    owner: owner__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.BeginWebBundleUploadRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for BeginWebBundleUploadResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.upload_id.is_empty() {
            len += 1;
        }
        if !self.missing_sha256.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        if self.receipt.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.BeginWebBundleUploadResponse", len)?;
        if !self.upload_id.is_empty() {
            struct_ser.serialize_field("upload_id", &self.upload_id)?;
        }
        if !self.missing_sha256.is_empty() {
            struct_ser.serialize_field("missing_sha256", &self.missing_sha256)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        if let Some(v) = self.receipt.as_ref() {
            struct_ser.serialize_field("receipt", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for BeginWebBundleUploadResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "upload_id",
            "uploadId",
            "missing_sha256",
            "missingSha256",
            "expires_at",
            "expiresAt",
            "receipt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UploadId,
            MissingSha256,
            ExpiresAt,
            Receipt,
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
                            "uploadId" | "upload_id" => Ok(GeneratedField::UploadId),
                            "missingSha256" | "missing_sha256" => Ok(GeneratedField::MissingSha256),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "receipt" => Ok(GeneratedField::Receipt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = BeginWebBundleUploadResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.BeginWebBundleUploadResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<BeginWebBundleUploadResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut upload_id__ = None;
                let mut missing_sha256__ = None;
                let mut expires_at__ = None;
                let mut receipt__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UploadId => {
                            if upload_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uploadId"));
                            }
                            upload_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MissingSha256 => {
                            if missing_sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("missingSha256"));
                            }
                            missing_sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::Receipt => {
                            if receipt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("receipt"));
                            }
                            receipt__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(BeginWebBundleUploadResponse {
                    upload_id: upload_id__.unwrap_or_default(),
                    missing_sha256: missing_sha256__.unwrap_or_default(),
                    expires_at: expires_at__,
                    receipt: receipt__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.BeginWebBundleUploadResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CiCheck {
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
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.conclusion.is_empty() {
            len += 1;
        }
        if self.check_id != 0 {
            len += 1;
        }
        if self.run_id != 0 {
            len += 1;
        }
        if self.job_id != 0 {
            len += 1;
        }
        if !self.html_url.is_empty() {
            len += 1;
        }
        if !self.app.is_empty() {
            len += 1;
        }
        if self.started_at.is_some() {
            len += 1;
        }
        if self.completed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CiCheck", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.conclusion.is_empty() {
            struct_ser.serialize_field("conclusion", &self.conclusion)?;
        }
        if self.check_id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("check_id", ToString::to_string(&self.check_id).as_str())?;
        }
        if self.run_id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("run_id", ToString::to_string(&self.run_id).as_str())?;
        }
        if self.job_id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("job_id", ToString::to_string(&self.job_id).as_str())?;
        }
        if !self.html_url.is_empty() {
            struct_ser.serialize_field("html_url", &self.html_url)?;
        }
        if !self.app.is_empty() {
            struct_ser.serialize_field("app", &self.app)?;
        }
        if let Some(v) = self.started_at.as_ref() {
            struct_ser.serialize_field("started_at", v)?;
        }
        if let Some(v) = self.completed_at.as_ref() {
            struct_ser.serialize_field("completed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CiCheck {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "state",
            "status",
            "conclusion",
            "check_id",
            "checkId",
            "run_id",
            "runId",
            "job_id",
            "jobId",
            "html_url",
            "htmlUrl",
            "app",
            "started_at",
            "startedAt",
            "completed_at",
            "completedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            State,
            Status,
            Conclusion,
            CheckId,
            RunId,
            JobId,
            HtmlUrl,
            App,
            StartedAt,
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
                            "name" => Ok(GeneratedField::Name),
                            "state" => Ok(GeneratedField::State),
                            "status" => Ok(GeneratedField::Status),
                            "conclusion" => Ok(GeneratedField::Conclusion),
                            "checkId" | "check_id" => Ok(GeneratedField::CheckId),
                            "runId" | "run_id" => Ok(GeneratedField::RunId),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "htmlUrl" | "html_url" => Ok(GeneratedField::HtmlUrl),
                            "app" => Ok(GeneratedField::App),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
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
            type Value = CiCheck;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CiCheck")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CiCheck, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut state__ = None;
                let mut status__ = None;
                let mut conclusion__ = None;
                let mut check_id__ = None;
                let mut run_id__ = None;
                let mut job_id__ = None;
                let mut html_url__ = None;
                let mut app__ = None;
                let mut started_at__ = None;
                let mut completed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Conclusion => {
                            if conclusion__.is_some() {
                                return Err(serde::de::Error::duplicate_field("conclusion"));
                            }
                            conclusion__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CheckId => {
                            if check_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("checkId"));
                            }
                            check_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RunId => {
                            if run_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runId"));
                            }
                            run_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::HtmlUrl => {
                            if html_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("htmlUrl"));
                            }
                            html_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::App => {
                            if app__.is_some() {
                                return Err(serde::de::Error::duplicate_field("app"));
                            }
                            app__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartedAt => {
                            if started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startedAt"));
                            }
                            started_at__ = map_.next_value()?;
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
                Ok(CiCheck {
                    name: name__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    conclusion: conclusion__.unwrap_or_default(),
                    check_id: check_id__.unwrap_or_default(),
                    run_id: run_id__.unwrap_or_default(),
                    job_id: job_id__.unwrap_or_default(),
                    html_url: html_url__.unwrap_or_default(),
                    app: app__.unwrap_or_default(),
                    started_at: started_at__,
                    completed_at: completed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CiCheck", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CiCheckSummary {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.total != 0 {
            len += 1;
        }
        if self.passed != 0 {
            len += 1;
        }
        if self.failed != 0 {
            len += 1;
        }
        if self.pending != 0 {
            len += 1;
        }
        if self.other != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CiCheckSummary", len)?;
        if self.total != 0 {
            struct_ser.serialize_field("total", &self.total)?;
        }
        if self.passed != 0 {
            struct_ser.serialize_field("passed", &self.passed)?;
        }
        if self.failed != 0 {
            struct_ser.serialize_field("failed", &self.failed)?;
        }
        if self.pending != 0 {
            struct_ser.serialize_field("pending", &self.pending)?;
        }
        if self.other != 0 {
            struct_ser.serialize_field("other", &self.other)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CiCheckSummary {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "total",
            "passed",
            "failed",
            "pending",
            "other",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Total,
            Passed,
            Failed,
            Pending,
            Other,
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
                            "total" => Ok(GeneratedField::Total),
                            "passed" => Ok(GeneratedField::Passed),
                            "failed" => Ok(GeneratedField::Failed),
                            "pending" => Ok(GeneratedField::Pending),
                            "other" => Ok(GeneratedField::Other),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CiCheckSummary;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CiCheckSummary")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CiCheckSummary, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut total__ = None;
                let mut passed__ = None;
                let mut failed__ = None;
                let mut pending__ = None;
                let mut other__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Total => {
                            if total__.is_some() {
                                return Err(serde::de::Error::duplicate_field("total"));
                            }
                            total__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Passed => {
                            if passed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("passed"));
                            }
                            passed__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Failed => {
                            if failed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("failed"));
                            }
                            failed__ = 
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
                        GeneratedField::Other => {
                            if other__.is_some() {
                                return Err(serde::de::Error::duplicate_field("other"));
                            }
                            other__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CiCheckSummary {
                    total: total__.unwrap_or_default(),
                    passed: passed__.unwrap_or_default(),
                    failed: failed__.unwrap_or_default(),
                    pending: pending__.unwrap_or_default(),
                    other: other__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CiCheckSummary", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CiJob {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.id != 0 {
            len += 1;
        }
        if self.run_id != 0 {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.conclusion.is_empty() {
            len += 1;
        }
        if !self.head_sha.is_empty() {
            len += 1;
        }
        if !self.html_url.is_empty() {
            len += 1;
        }
        if self.started_at.is_some() {
            len += 1;
        }
        if self.completed_at.is_some() {
            len += 1;
        }
        if !self.steps.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CiJob", len)?;
        if self.id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("id", ToString::to_string(&self.id).as_str())?;
        }
        if self.run_id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("run_id", ToString::to_string(&self.run_id).as_str())?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.conclusion.is_empty() {
            struct_ser.serialize_field("conclusion", &self.conclusion)?;
        }
        if !self.head_sha.is_empty() {
            struct_ser.serialize_field("head_sha", &self.head_sha)?;
        }
        if !self.html_url.is_empty() {
            struct_ser.serialize_field("html_url", &self.html_url)?;
        }
        if let Some(v) = self.started_at.as_ref() {
            struct_ser.serialize_field("started_at", v)?;
        }
        if let Some(v) = self.completed_at.as_ref() {
            struct_ser.serialize_field("completed_at", v)?;
        }
        if !self.steps.is_empty() {
            struct_ser.serialize_field("steps", &self.steps)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CiJob {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "run_id",
            "runId",
            "name",
            "status",
            "conclusion",
            "head_sha",
            "headSha",
            "html_url",
            "htmlUrl",
            "started_at",
            "startedAt",
            "completed_at",
            "completedAt",
            "steps",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            RunId,
            Name,
            Status,
            Conclusion,
            HeadSha,
            HtmlUrl,
            StartedAt,
            CompletedAt,
            Steps,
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
                            "runId" | "run_id" => Ok(GeneratedField::RunId),
                            "name" => Ok(GeneratedField::Name),
                            "status" => Ok(GeneratedField::Status),
                            "conclusion" => Ok(GeneratedField::Conclusion),
                            "headSha" | "head_sha" => Ok(GeneratedField::HeadSha),
                            "htmlUrl" | "html_url" => Ok(GeneratedField::HtmlUrl),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
                            "completedAt" | "completed_at" => Ok(GeneratedField::CompletedAt),
                            "steps" => Ok(GeneratedField::Steps),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CiJob;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CiJob")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CiJob, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut run_id__ = None;
                let mut name__ = None;
                let mut status__ = None;
                let mut conclusion__ = None;
                let mut head_sha__ = None;
                let mut html_url__ = None;
                let mut started_at__ = None;
                let mut completed_at__ = None;
                let mut steps__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RunId => {
                            if run_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runId"));
                            }
                            run_id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Conclusion => {
                            if conclusion__.is_some() {
                                return Err(serde::de::Error::duplicate_field("conclusion"));
                            }
                            conclusion__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeadSha => {
                            if head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headSha"));
                            }
                            head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HtmlUrl => {
                            if html_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("htmlUrl"));
                            }
                            html_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartedAt => {
                            if started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startedAt"));
                            }
                            started_at__ = map_.next_value()?;
                        }
                        GeneratedField::CompletedAt => {
                            if completed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("completedAt"));
                            }
                            completed_at__ = map_.next_value()?;
                        }
                        GeneratedField::Steps => {
                            if steps__.is_some() {
                                return Err(serde::de::Error::duplicate_field("steps"));
                            }
                            steps__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CiJob {
                    id: id__.unwrap_or_default(),
                    run_id: run_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    conclusion: conclusion__.unwrap_or_default(),
                    head_sha: head_sha__.unwrap_or_default(),
                    html_url: html_url__.unwrap_or_default(),
                    started_at: started_at__,
                    completed_at: completed_at__,
                    steps: steps__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CiJob", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CiJobLog {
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
        if self.job.is_some() {
            len += 1;
        }
        if !self.steps.is_empty() {
            len += 1;
        }
        if self.full {
            len += 1;
        }
        if !self.log.is_empty() {
            len += 1;
        }
        if !self.excerpt.is_empty() {
            len += 1;
        }
        if self.truncated {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CiJobLog", len)?;
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if let Some(v) = self.job.as_ref() {
            struct_ser.serialize_field("job", v)?;
        }
        if !self.steps.is_empty() {
            struct_ser.serialize_field("steps", &self.steps)?;
        }
        if self.full {
            struct_ser.serialize_field("full", &self.full)?;
        }
        if !self.log.is_empty() {
            struct_ser.serialize_field("log", &self.log)?;
        }
        if !self.excerpt.is_empty() {
            struct_ser.serialize_field("excerpt", &self.excerpt)?;
        }
        if self.truncated {
            struct_ser.serialize_field("truncated", &self.truncated)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CiJobLog {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "repo",
            "job",
            "steps",
            "full",
            "log",
            "excerpt",
            "truncated",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Repo,
            Job,
            Steps,
            Full,
            Log,
            Excerpt,
            Truncated,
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
                            "job" => Ok(GeneratedField::Job),
                            "steps" => Ok(GeneratedField::Steps),
                            "full" => Ok(GeneratedField::Full),
                            "log" => Ok(GeneratedField::Log),
                            "excerpt" => Ok(GeneratedField::Excerpt),
                            "truncated" => Ok(GeneratedField::Truncated),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CiJobLog;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CiJobLog")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CiJobLog, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut repo__ = None;
                let mut job__ = None;
                let mut steps__ = None;
                let mut full__ = None;
                let mut log__ = None;
                let mut excerpt__ = None;
                let mut truncated__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Job => {
                            if job__.is_some() {
                                return Err(serde::de::Error::duplicate_field("job"));
                            }
                            job__ = map_.next_value()?;
                        }
                        GeneratedField::Steps => {
                            if steps__.is_some() {
                                return Err(serde::de::Error::duplicate_field("steps"));
                            }
                            steps__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Full => {
                            if full__.is_some() {
                                return Err(serde::de::Error::duplicate_field("full"));
                            }
                            full__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Log => {
                            if log__.is_some() {
                                return Err(serde::de::Error::duplicate_field("log"));
                            }
                            log__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Excerpt => {
                            if excerpt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("excerpt"));
                            }
                            excerpt__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Truncated => {
                            if truncated__.is_some() {
                                return Err(serde::de::Error::duplicate_field("truncated"));
                            }
                            truncated__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CiJobLog {
                    repo: repo__.unwrap_or_default(),
                    job: job__,
                    steps: steps__.unwrap_or_default(),
                    full: full__.unwrap_or_default(),
                    log: log__.unwrap_or_default(),
                    excerpt: excerpt__.unwrap_or_default(),
                    truncated: truncated__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CiJobLog", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CiJobStep {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.number != 0 {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.conclusion.is_empty() {
            len += 1;
        }
        if self.started_at.is_some() {
            len += 1;
        }
        if self.completed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CiJobStep", len)?;
        if self.number != 0 {
            struct_ser.serialize_field("number", &self.number)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.conclusion.is_empty() {
            struct_ser.serialize_field("conclusion", &self.conclusion)?;
        }
        if let Some(v) = self.started_at.as_ref() {
            struct_ser.serialize_field("started_at", v)?;
        }
        if let Some(v) = self.completed_at.as_ref() {
            struct_ser.serialize_field("completed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CiJobStep {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "number",
            "name",
            "status",
            "conclusion",
            "started_at",
            "startedAt",
            "completed_at",
            "completedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Number,
            Name,
            Status,
            Conclusion,
            StartedAt,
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
                            "number" => Ok(GeneratedField::Number),
                            "name" => Ok(GeneratedField::Name),
                            "status" => Ok(GeneratedField::Status),
                            "conclusion" => Ok(GeneratedField::Conclusion),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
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
            type Value = CiJobStep;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CiJobStep")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CiJobStep, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut number__ = None;
                let mut name__ = None;
                let mut status__ = None;
                let mut conclusion__ = None;
                let mut started_at__ = None;
                let mut completed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Conclusion => {
                            if conclusion__.is_some() {
                                return Err(serde::de::Error::duplicate_field("conclusion"));
                            }
                            conclusion__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartedAt => {
                            if started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startedAt"));
                            }
                            started_at__ = map_.next_value()?;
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
                Ok(CiJobStep {
                    number: number__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    conclusion: conclusion__.unwrap_or_default(),
                    started_at: started_at__,
                    completed_at: completed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CiJobStep", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CloseUpstreamPullRequestRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.comment.is_empty() {
            len += 1;
        }
        if !self.on_behalf_of.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CloseUpstreamPullRequestRequest", len)?;
        if !self.comment.is_empty() {
            struct_ser.serialize_field("comment", &self.comment)?;
        }
        if !self.on_behalf_of.is_empty() {
            struct_ser.serialize_field("on_behalf_of", &self.on_behalf_of)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CloseUpstreamPullRequestRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "comment",
            "on_behalf_of",
            "onBehalfOf",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Comment,
            OnBehalfOf,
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
                            "comment" => Ok(GeneratedField::Comment),
                            "onBehalfOf" | "on_behalf_of" => Ok(GeneratedField::OnBehalfOf),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CloseUpstreamPullRequestRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CloseUpstreamPullRequestRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CloseUpstreamPullRequestRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut comment__ = None;
                let mut on_behalf_of__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Comment => {
                            if comment__.is_some() {
                                return Err(serde::de::Error::duplicate_field("comment"));
                            }
                            comment__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OnBehalfOf => {
                            if on_behalf_of__.is_some() {
                                return Err(serde::de::Error::duplicate_field("onBehalfOf"));
                            }
                            on_behalf_of__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CloseUpstreamPullRequestRequest {
                    comment: comment__.unwrap_or_default(),
                    on_behalf_of: on_behalf_of__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CloseUpstreamPullRequestRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CollaboratorEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.collaborator.is_some() {
            len += 1;
        }
        if !self.access_level.is_empty() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CollaboratorEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.collaborator.as_ref() {
            struct_ser.serialize_field("collaborator", v)?;
        }
        if !self.access_level.is_empty() {
            struct_ser.serialize_field("access_level", &self.access_level)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CollaboratorEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "collaborator",
            "access_level",
            "accessLevel",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            Collaborator,
            AccessLevel,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "collaborator" => Ok(GeneratedField::Collaborator),
                            "accessLevel" | "access_level" => Ok(GeneratedField::AccessLevel),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CollaboratorEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CollaboratorEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CollaboratorEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut collaborator__ = None;
                let mut access_level__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Collaborator => {
                            if collaborator__.is_some() {
                                return Err(serde::de::Error::duplicate_field("collaborator"));
                            }
                            collaborator__ = map_.next_value()?;
                        }
                        GeneratedField::AccessLevel => {
                            if access_level__.is_some() {
                                return Err(serde::de::Error::duplicate_field("accessLevel"));
                            }
                            access_level__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CollaboratorEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    collaborator: collaborator__,
                    access_level: access_level__.unwrap_or_default(),
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CollaboratorEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CommentInfo {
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
        if !self.body.is_empty() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CommentInfo", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CommentInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "body",
            "author",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Body,
            Author,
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
                            "body" => Ok(GeneratedField::Body),
                            "author" => Ok(GeneratedField::Author),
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
            type Value = CommentInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CommentInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CommentInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut body__ = None;
                let mut author__ = None;
                let mut created_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CommentInfo {
                    id: id__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    author: author__,
                    created_at: created_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CommentInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CommitAuthor {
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
        if !self.email.is_empty() {
            len += 1;
        }
        if self.date.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CommitAuthor", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.email.is_empty() {
            struct_ser.serialize_field("email", &self.email)?;
        }
        if let Some(v) = self.date.as_ref() {
            struct_ser.serialize_field("date", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CommitAuthor {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "email",
            "date",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Email,
            Date,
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
                            "email" => Ok(GeneratedField::Email),
                            "date" => Ok(GeneratedField::Date),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CommitAuthor;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CommitAuthor")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CommitAuthor, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut email__ = None;
                let mut date__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Email => {
                            if email__.is_some() {
                                return Err(serde::de::Error::duplicate_field("email"));
                            }
                            email__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Date => {
                            if date__.is_some() {
                                return Err(serde::de::Error::duplicate_field("date"));
                            }
                            date__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CommitAuthor {
                    name: name__.unwrap_or_default(),
                    email: email__.unwrap_or_default(),
                    date: date__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CommitAuthor", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CommitInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.sha.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.message.is_empty() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.committer.is_some() {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CommitInfo", len)?;
        if !self.sha.is_empty() {
            struct_ser.serialize_field("sha", &self.sha)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.committer.as_ref() {
            struct_ser.serialize_field("committer", v)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CommitInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sha",
            "title",
            "message",
            "author",
            "committer",
            "timestamp",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Sha,
            Title,
            Message,
            Author,
            Committer,
            Timestamp,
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
                            "sha" => Ok(GeneratedField::Sha),
                            "title" => Ok(GeneratedField::Title),
                            "message" => Ok(GeneratedField::Message),
                            "author" => Ok(GeneratedField::Author),
                            "committer" => Ok(GeneratedField::Committer),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CommitInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CommitInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CommitInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut sha__ = None;
                let mut title__ = None;
                let mut message__ = None;
                let mut author__ = None;
                let mut committer__ = None;
                let mut timestamp__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Sha => {
                            if sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha"));
                            }
                            sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::Committer => {
                            if committer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("committer"));
                            }
                            committer__ = map_.next_value()?;
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CommitInfo {
                    sha: sha__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    author: author__,
                    committer: committer__,
                    timestamp: timestamp__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CommitInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteAppStateWriteRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.grant.is_some() {
            len += 1;
        }
        if !self.write_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CompleteAppStateWriteRequest", len)?;
        if let Some(v) = self.grant.as_ref() {
            struct_ser.serialize_field("grant", v)?;
        }
        if !self.write_id.is_empty() {
            struct_ser.serialize_field("write_id", &self.write_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteAppStateWriteRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "grant",
            "write_id",
            "writeId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Grant,
            WriteId,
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
                            "grant" => Ok(GeneratedField::Grant),
                            "writeId" | "write_id" => Ok(GeneratedField::WriteId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteAppStateWriteRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CompleteAppStateWriteRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteAppStateWriteRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut grant__ = None;
                let mut write_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Grant => {
                            if grant__.is_some() {
                                return Err(serde::de::Error::duplicate_field("grant"));
                            }
                            grant__ = map_.next_value()?;
                        }
                        GeneratedField::WriteId => {
                            if write_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("writeId"));
                            }
                            write_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteAppStateWriteRequest {
                    grant: grant__,
                    write_id: write_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CompleteAppStateWriteRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteAppStateWriteResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.snapshot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CompleteAppStateWriteResponse", len)?;
        if let Some(v) = self.snapshot.as_ref() {
            struct_ser.serialize_field("snapshot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteAppStateWriteResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Snapshot,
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
                            "snapshot" => Ok(GeneratedField::Snapshot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteAppStateWriteResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CompleteAppStateWriteResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteAppStateWriteResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Snapshot => {
                            if snapshot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshot"));
                            }
                            snapshot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteAppStateWriteResponse {
                    snapshot: snapshot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CompleteAppStateWriteResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteWebBundleUploadRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.upload_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CompleteWebBundleUploadRequest", len)?;
        if !self.upload_id.is_empty() {
            struct_ser.serialize_field("upload_id", &self.upload_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteWebBundleUploadRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "upload_id",
            "uploadId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UploadId,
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
                            "uploadId" | "upload_id" => Ok(GeneratedField::UploadId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteWebBundleUploadRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CompleteWebBundleUploadRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteWebBundleUploadRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut upload_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UploadId => {
                            if upload_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uploadId"));
                            }
                            upload_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteWebBundleUploadRequest {
                    upload_id: upload_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CompleteWebBundleUploadRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CompleteWebBundleUploadResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.receipt.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CompleteWebBundleUploadResponse", len)?;
        if let Some(v) = self.receipt.as_ref() {
            struct_ser.serialize_field("receipt", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CompleteWebBundleUploadResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "receipt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Receipt,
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
                            "receipt" => Ok(GeneratedField::Receipt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CompleteWebBundleUploadResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CompleteWebBundleUploadResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CompleteWebBundleUploadResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut receipt__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Receipt => {
                            if receipt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("receipt"));
                            }
                            receipt__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CompleteWebBundleUploadResponse {
                    receipt: receipt__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CompleteWebBundleUploadResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateAppStateSlotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.build.is_some() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CreateAppStateSlotRequest", len)?;
        if let Some(v) = self.build.as_ref() {
            struct_ser.serialize_field("build", v)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateAppStateSlotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "build",
            "label",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Build,
            Label,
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
                            "build" => Ok(GeneratedField::Build),
                            "label" => Ok(GeneratedField::Label),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateAppStateSlotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CreateAppStateSlotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateAppStateSlotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut build__ = None;
                let mut label__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Build => {
                            if build__.is_some() {
                                return Err(serde::de::Error::duplicate_field("build"));
                            }
                            build__ = map_.next_value()?;
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateAppStateSlotRequest {
                    build: build__,
                    label: label__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CreateAppStateSlotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateAppStateSlotResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.slot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CreateAppStateSlotResponse", len)?;
        if let Some(v) = self.slot.as_ref() {
            struct_ser.serialize_field("slot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateAppStateSlotResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "slot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Slot,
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
                            "slot" => Ok(GeneratedField::Slot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateAppStateSlotResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CreateAppStateSlotResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateAppStateSlotResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut slot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Slot => {
                            if slot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slot"));
                            }
                            slot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateAppStateSlotResponse {
                    slot: slot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CreateAppStateSlotResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateCommentRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.body.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CreateCommentRequest", len)?;
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateCommentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "body",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Body,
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
                            "body" => Ok(GeneratedField::Body),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateCommentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CreateCommentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateCommentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut body__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateCommentRequest {
                    body: body__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CreateCommentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateIssueRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.assignee_id.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CreateIssueRequest", len)?;
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.assignee_id.as_ref() {
            struct_ser.serialize_field("assignee_id", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateIssueRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "title",
            "body",
            "labels",
            "assignee_id",
            "assigneeId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Title,
            Body,
            Labels,
            AssigneeId,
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
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "labels" => Ok(GeneratedField::Labels),
                            "assigneeId" | "assignee_id" => Ok(GeneratedField::AssigneeId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateIssueRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CreateIssueRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateIssueRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut title__ = None;
                let mut body__ = None;
                let mut labels__ = None;
                let mut assignee_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AssigneeId => {
                            if assignee_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assigneeId"));
                            }
                            assignee_id__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateIssueRequest {
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    assignee_id: assignee_id__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CreateIssueRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreatePullRequestRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.source_branch.is_empty() {
            len += 1;
        }
        if !self.target_branch.is_empty() {
            len += 1;
        }
        if self.assignee_id.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.CreatePullRequestRequest", len)?;
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.source_branch.is_empty() {
            struct_ser.serialize_field("source_branch", &self.source_branch)?;
        }
        if !self.target_branch.is_empty() {
            struct_ser.serialize_field("target_branch", &self.target_branch)?;
        }
        if let Some(v) = self.assignee_id.as_ref() {
            struct_ser.serialize_field("assignee_id", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreatePullRequestRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "title",
            "body",
            "source_branch",
            "sourceBranch",
            "target_branch",
            "targetBranch",
            "assignee_id",
            "assigneeId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Title,
            Body,
            SourceBranch,
            TargetBranch,
            AssigneeId,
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
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "sourceBranch" | "source_branch" => Ok(GeneratedField::SourceBranch),
                            "targetBranch" | "target_branch" => Ok(GeneratedField::TargetBranch),
                            "assigneeId" | "assignee_id" => Ok(GeneratedField::AssigneeId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreatePullRequestRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.CreatePullRequestRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreatePullRequestRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut title__ = None;
                let mut body__ = None;
                let mut source_branch__ = None;
                let mut target_branch__ = None;
                let mut assignee_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourceBranch => {
                            if source_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceBranch"));
                            }
                            source_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetBranch => {
                            if target_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetBranch"));
                            }
                            target_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AssigneeId => {
                            if assignee_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assigneeId"));
                            }
                            assignee_id__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreatePullRequestRequest {
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    source_branch: source_branch__.unwrap_or_default(),
                    target_branch: target_branch__.unwrap_or_default(),
                    assignee_id: assignee_id__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.CreatePullRequestRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DeclineAppStateInvitationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.invitation_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.DeclineAppStateInvitationRequest", len)?;
        if !self.invitation_id.is_empty() {
            struct_ser.serialize_field("invitation_id", &self.invitation_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DeclineAppStateInvitationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "invitation_id",
            "invitationId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InvitationId,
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
                            "invitationId" | "invitation_id" => Ok(GeneratedField::InvitationId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DeclineAppStateInvitationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.DeclineAppStateInvitationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DeclineAppStateInvitationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut invitation_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InvitationId => {
                            if invitation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("invitationId"));
                            }
                            invitation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DeclineAppStateInvitationRequest {
                    invitation_id: invitation_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.DeclineAppStateInvitationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DeclineAppStateInvitationResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.invitation.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.DeclineAppStateInvitationResponse", len)?;
        if let Some(v) = self.invitation.as_ref() {
            struct_ser.serialize_field("invitation", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DeclineAppStateInvitationResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "invitation",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Invitation,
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
                            "invitation" => Ok(GeneratedField::Invitation),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DeclineAppStateInvitationResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.DeclineAppStateInvitationResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DeclineAppStateInvitationResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut invitation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Invitation => {
                            if invitation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("invitation"));
                            }
                            invitation__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DeclineAppStateInvitationResponse {
                    invitation: invitation__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.DeclineAppStateInvitationResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DeleteAllAppStateRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let len = 0;
        let struct_ser = serializer.serialize_struct("workfort.combine.v1.DeleteAllAppStateRequest", len)?;
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DeleteAllAppStateRequest {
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
            type Value = DeleteAllAppStateRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.DeleteAllAppStateRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DeleteAllAppStateRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                while map_.next_key::<GeneratedField>()?.is_some() {
                    let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                }
                Ok(DeleteAllAppStateRequest {
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.DeleteAllAppStateRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DeleteAllAppStateResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let len = 0;
        let struct_ser = serializer.serialize_struct("workfort.combine.v1.DeleteAllAppStateResponse", len)?;
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DeleteAllAppStateResponse {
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
            type Value = DeleteAllAppStateResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.DeleteAllAppStateResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DeleteAllAppStateResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                while map_.next_key::<GeneratedField>()?.is_some() {
                    let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                }
                Ok(DeleteAllAppStateResponse {
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.DeleteAllAppStateResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DeleteAppStateSlotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.slot_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.DeleteAppStateSlotRequest", len)?;
        if !self.slot_id.is_empty() {
            struct_ser.serialize_field("slot_id", &self.slot_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DeleteAppStateSlotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "slot_id",
            "slotId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SlotId,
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
                            "slotId" | "slot_id" => Ok(GeneratedField::SlotId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DeleteAppStateSlotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.DeleteAppStateSlotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DeleteAppStateSlotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut slot_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SlotId => {
                            if slot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slotId"));
                            }
                            slot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DeleteAppStateSlotRequest {
                    slot_id: slot_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.DeleteAppStateSlotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DeleteAppStateSlotResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let len = 0;
        let struct_ser = serializer.serialize_struct("workfort.combine.v1.DeleteAppStateSlotResponse", len)?;
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DeleteAppStateSlotResponse {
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
            type Value = DeleteAppStateSlotResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.DeleteAppStateSlotResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DeleteAppStateSlotResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                while map_.next_key::<GeneratedField>()?.is_some() {
                    let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                }
                Ok(DeleteAppStateSlotResponse {
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.DeleteAppStateSlotResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DiscardAppStateConflictRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.snapshot_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.DiscardAppStateConflictRequest", len)?;
        if !self.snapshot_id.is_empty() {
            struct_ser.serialize_field("snapshot_id", &self.snapshot_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DiscardAppStateConflictRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshot_id",
            "snapshotId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SnapshotId,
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
                            "snapshotId" | "snapshot_id" => Ok(GeneratedField::SnapshotId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DiscardAppStateConflictRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.DiscardAppStateConflictRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DiscardAppStateConflictRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshot_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SnapshotId => {
                            if snapshot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotId"));
                            }
                            snapshot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DiscardAppStateConflictRequest {
                    snapshot_id: snapshot_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.DiscardAppStateConflictRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DiscardAppStateConflictResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let len = 0;
        let struct_ser = serializer.serialize_struct("workfort.combine.v1.DiscardAppStateConflictResponse", len)?;
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DiscardAppStateConflictResponse {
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
            type Value = DiscardAppStateConflictResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.DiscardAppStateConflictResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DiscardAppStateConflictResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                while map_.next_key::<GeneratedField>()?.is_some() {
                    let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                }
                Ok(DiscardAppStateConflictResponse {
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.DiscardAppStateConflictResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ForkAppStateSnapshotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.snapshot_id.is_empty() {
            len += 1;
        }
        if self.destination.is_some() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ForkAppStateSnapshotRequest", len)?;
        if !self.snapshot_id.is_empty() {
            struct_ser.serialize_field("snapshot_id", &self.snapshot_id)?;
        }
        if let Some(v) = self.destination.as_ref() {
            struct_ser.serialize_field("destination", v)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ForkAppStateSnapshotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshot_id",
            "snapshotId",
            "destination",
            "label",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SnapshotId,
            Destination,
            Label,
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
                            "snapshotId" | "snapshot_id" => Ok(GeneratedField::SnapshotId),
                            "destination" => Ok(GeneratedField::Destination),
                            "label" => Ok(GeneratedField::Label),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ForkAppStateSnapshotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ForkAppStateSnapshotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ForkAppStateSnapshotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshot_id__ = None;
                let mut destination__ = None;
                let mut label__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SnapshotId => {
                            if snapshot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotId"));
                            }
                            snapshot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Destination => {
                            if destination__.is_some() {
                                return Err(serde::de::Error::duplicate_field("destination"));
                            }
                            destination__ = map_.next_value()?;
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ForkAppStateSnapshotRequest {
                    snapshot_id: snapshot_id__.unwrap_or_default(),
                    destination: destination__,
                    label: label__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ForkAppStateSnapshotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ForkAppStateSnapshotResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.slot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ForkAppStateSnapshotResponse", len)?;
        if let Some(v) = self.slot.as_ref() {
            struct_ser.serialize_field("slot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ForkAppStateSnapshotResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "slot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Slot,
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
                            "slot" => Ok(GeneratedField::Slot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ForkAppStateSnapshotResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ForkAppStateSnapshotResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ForkAppStateSnapshotResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut slot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Slot => {
                            if slot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slot"));
                            }
                            slot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ForkAppStateSnapshotResponse {
                    slot: slot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ForkAppStateSnapshotResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetWebBundleVisibilityRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.game_id.is_empty() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.GetWebBundleVisibilityRequest", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.game_id.is_empty() {
            struct_ser.serialize_field("game_id", &self.game_id)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetWebBundleVisibilityRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "game_id",
            "gameId",
            "channel",
            "app_id",
            "appId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            GameId,
            Channel,
            AppId,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "gameId" | "game_id" => Ok(GeneratedField::GameId),
                            "channel" => Ok(GeneratedField::Channel),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetWebBundleVisibilityRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.GetWebBundleVisibilityRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetWebBundleVisibilityRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut game_id__ = None;
                let mut channel__ = None;
                let mut app_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(GetWebBundleVisibilityRequest {
                    project_id: project_id__.unwrap_or_default(),
                    game_id: game_id__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    app_id: app_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.GetWebBundleVisibilityRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetWebBundleVisibilityResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.visibility.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.GetWebBundleVisibilityResponse", len)?;
        if let Some(v) = self.visibility.as_ref() {
            struct_ser.serialize_field("visibility", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetWebBundleVisibilityResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "visibility",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Visibility,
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
                            "visibility" => Ok(GeneratedField::Visibility),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetWebBundleVisibilityResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.GetWebBundleVisibilityResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetWebBundleVisibilityResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut visibility__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Visibility => {
                            if visibility__.is_some() {
                                return Err(serde::de::Error::duplicate_field("visibility"));
                            }
                            visibility__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(GetWebBundleVisibilityResponse {
                    visibility: visibility__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.GetWebBundleVisibilityResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Issue {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.number != 0 {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.resolution.is_empty() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.assignee.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.closed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.Issue", len)?;
        if self.number != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("number", ToString::to_string(&self.number).as_str())?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.resolution.is_empty() {
            struct_ser.serialize_field("resolution", &self.resolution)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.assignee.as_ref() {
            struct_ser.serialize_field("assignee", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.closed_at.as_ref() {
            struct_ser.serialize_field("closed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Issue {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "number",
            "title",
            "body",
            "status",
            "resolution",
            "author",
            "assignee",
            "labels",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "closed_at",
            "closedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Number,
            Title,
            Body,
            Status,
            Resolution,
            Author,
            Assignee,
            Labels,
            CreatedAt,
            UpdatedAt,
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
                            "number" => Ok(GeneratedField::Number),
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "status" => Ok(GeneratedField::Status),
                            "resolution" => Ok(GeneratedField::Resolution),
                            "author" => Ok(GeneratedField::Author),
                            "assignee" => Ok(GeneratedField::Assignee),
                            "labels" => Ok(GeneratedField::Labels),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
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
            type Value = Issue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.Issue")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Issue, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut number__ = None;
                let mut title__ = None;
                let mut body__ = None;
                let mut status__ = None;
                let mut resolution__ = None;
                let mut author__ = None;
                let mut assignee__ = None;
                let mut labels__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut closed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Resolution => {
                            if resolution__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resolution"));
                            }
                            resolution__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::Assignee => {
                            if assignee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignee"));
                            }
                            assignee__ = map_.next_value()?;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(map_.next_value()?);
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
                        GeneratedField::ClosedAt => {
                            if closed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("closedAt"));
                            }
                            closed_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Issue {
                    number: number__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    resolution: resolution__.unwrap_or_default(),
                    author: author__,
                    assignee: assignee__,
                    labels: labels__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    closed_at: closed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.Issue", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IssueComment {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.id != 0 {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.IssueComment", len)?;
        if self.id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("id", ToString::to_string(&self.id).as_str())?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IssueComment {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "author",
            "body",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Author,
            Body,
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
                            "author" => Ok(GeneratedField::Author),
                            "body" => Ok(GeneratedField::Body),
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
            type Value = IssueComment;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.IssueComment")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IssueComment, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut author__ = None;
                let mut body__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IssueComment {
                    id: id__.unwrap_or_default(),
                    author: author__,
                    body: body__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.IssueComment", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IssueEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.issue.is_some() {
            len += 1;
        }
        if !self.old_status.is_empty() {
            len += 1;
        }
        if !self.new_status.is_empty() {
            len += 1;
        }
        if !self.resolution.is_empty() {
            len += 1;
        }
        if self.comment.is_some() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.IssueEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.issue.as_ref() {
            struct_ser.serialize_field("issue", v)?;
        }
        if !self.old_status.is_empty() {
            struct_ser.serialize_field("old_status", &self.old_status)?;
        }
        if !self.new_status.is_empty() {
            struct_ser.serialize_field("new_status", &self.new_status)?;
        }
        if !self.resolution.is_empty() {
            struct_ser.serialize_field("resolution", &self.resolution)?;
        }
        if let Some(v) = self.comment.as_ref() {
            struct_ser.serialize_field("comment", v)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IssueEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "issue",
            "old_status",
            "oldStatus",
            "new_status",
            "newStatus",
            "resolution",
            "comment",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            Issue,
            OldStatus,
            NewStatus,
            Resolution,
            Comment,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "issue" => Ok(GeneratedField::Issue),
                            "oldStatus" | "old_status" => Ok(GeneratedField::OldStatus),
                            "newStatus" | "new_status" => Ok(GeneratedField::NewStatus),
                            "resolution" => Ok(GeneratedField::Resolution),
                            "comment" => Ok(GeneratedField::Comment),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = IssueEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.IssueEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IssueEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut issue__ = None;
                let mut old_status__ = None;
                let mut new_status__ = None;
                let mut resolution__ = None;
                let mut comment__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Issue => {
                            if issue__.is_some() {
                                return Err(serde::de::Error::duplicate_field("issue"));
                            }
                            issue__ = map_.next_value()?;
                        }
                        GeneratedField::OldStatus => {
                            if old_status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("oldStatus"));
                            }
                            old_status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NewStatus => {
                            if new_status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("newStatus"));
                            }
                            new_status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Resolution => {
                            if resolution__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resolution"));
                            }
                            resolution__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Comment => {
                            if comment__.is_some() {
                                return Err(serde::de::Error::duplicate_field("comment"));
                            }
                            comment__ = map_.next_value()?;
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IssueEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    issue: issue__,
                    old_status: old_status__.unwrap_or_default(),
                    new_status: new_status__.unwrap_or_default(),
                    resolution: resolution__.unwrap_or_default(),
                    comment: comment__,
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.IssueEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for IssueInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.number != 0 {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.resolution.is_empty() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.assignee.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.closed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.IssueInfo", len)?;
        if self.number != 0 {
            struct_ser.serialize_field("number", &self.number)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.resolution.is_empty() {
            struct_ser.serialize_field("resolution", &self.resolution)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.assignee.as_ref() {
            struct_ser.serialize_field("assignee", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.closed_at.as_ref() {
            struct_ser.serialize_field("closed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for IssueInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "number",
            "title",
            "body",
            "status",
            "resolution",
            "author",
            "assignee",
            "labels",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "closed_at",
            "closedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Number,
            Title,
            Body,
            Status,
            Resolution,
            Author,
            Assignee,
            Labels,
            CreatedAt,
            UpdatedAt,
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
                            "number" => Ok(GeneratedField::Number),
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "status" => Ok(GeneratedField::Status),
                            "resolution" => Ok(GeneratedField::Resolution),
                            "author" => Ok(GeneratedField::Author),
                            "assignee" => Ok(GeneratedField::Assignee),
                            "labels" => Ok(GeneratedField::Labels),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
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
            type Value = IssueInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.IssueInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<IssueInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut number__ = None;
                let mut title__ = None;
                let mut body__ = None;
                let mut status__ = None;
                let mut resolution__ = None;
                let mut author__ = None;
                let mut assignee__ = None;
                let mut labels__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut closed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Resolution => {
                            if resolution__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resolution"));
                            }
                            resolution__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::Assignee => {
                            if assignee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignee"));
                            }
                            assignee__ = map_.next_value()?;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(map_.next_value()?);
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
                        GeneratedField::ClosedAt => {
                            if closed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("closedAt"));
                            }
                            closed_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(IssueInfo {
                    number: number__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    resolution: resolution__.unwrap_or_default(),
                    author: author__,
                    assignee: assignee__,
                    labels: labels__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    closed_at: closed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.IssueInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAppStateInvitationsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.direction.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.snapshot_id.is_empty() {
            len += 1;
        }
        if self.page_size != 0 {
            len += 1;
        }
        if !self.page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListAppStateInvitationsRequest", len)?;
        if !self.direction.is_empty() {
            struct_ser.serialize_field("direction", &self.direction)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.snapshot_id.is_empty() {
            struct_ser.serialize_field("snapshot_id", &self.snapshot_id)?;
        }
        if self.page_size != 0 {
            struct_ser.serialize_field("page_size", &self.page_size)?;
        }
        if !self.page_token.is_empty() {
            struct_ser.serialize_field("page_token", &self.page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAppStateInvitationsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "direction",
            "state",
            "snapshot_id",
            "snapshotId",
            "page_size",
            "pageSize",
            "page_token",
            "pageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Direction,
            State,
            SnapshotId,
            PageSize,
            PageToken,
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
                            "direction" => Ok(GeneratedField::Direction),
                            "state" => Ok(GeneratedField::State),
                            "snapshotId" | "snapshot_id" => Ok(GeneratedField::SnapshotId),
                            "pageSize" | "page_size" => Ok(GeneratedField::PageSize),
                            "pageToken" | "page_token" => Ok(GeneratedField::PageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListAppStateInvitationsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListAppStateInvitationsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAppStateInvitationsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut direction__ = None;
                let mut state__ = None;
                let mut snapshot_id__ = None;
                let mut page_size__ = None;
                let mut page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Direction => {
                            if direction__.is_some() {
                                return Err(serde::de::Error::duplicate_field("direction"));
                            }
                            direction__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SnapshotId => {
                            if snapshot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotId"));
                            }
                            snapshot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PageSize => {
                            if page_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageSize"));
                            }
                            page_size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PageToken => {
                            if page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageToken"));
                            }
                            page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListAppStateInvitationsRequest {
                    direction: direction__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    snapshot_id: snapshot_id__.unwrap_or_default(),
                    page_size: page_size__.unwrap_or_default(),
                    page_token: page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListAppStateInvitationsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAppStateInvitationsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.invitations.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListAppStateInvitationsResponse", len)?;
        if !self.invitations.is_empty() {
            struct_ser.serialize_field("invitations", &self.invitations)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAppStateInvitationsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "invitations",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Invitations,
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
                            "invitations" => Ok(GeneratedField::Invitations),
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
            type Value = ListAppStateInvitationsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListAppStateInvitationsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAppStateInvitationsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut invitations__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Invitations => {
                            if invitations__.is_some() {
                                return Err(serde::de::Error::duplicate_field("invitations"));
                            }
                            invitations__ = Some(map_.next_value()?);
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
                Ok(ListAppStateInvitationsResponse {
                    invitations: invitations__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListAppStateInvitationsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAppStateSlotsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        if !self.bundle_digest.is_empty() {
            len += 1;
        }
        if !self.label_query.is_empty() {
            len += 1;
        }
        if self.conflicts_only {
            len += 1;
        }
        if self.page_size != 0 {
            len += 1;
        }
        if !self.page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListAppStateSlotsRequest", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        if !self.bundle_digest.is_empty() {
            struct_ser.serialize_field("bundle_digest", &self.bundle_digest)?;
        }
        if !self.label_query.is_empty() {
            struct_ser.serialize_field("label_query", &self.label_query)?;
        }
        if self.conflicts_only {
            struct_ser.serialize_field("conflicts_only", &self.conflicts_only)?;
        }
        if self.page_size != 0 {
            struct_ser.serialize_field("page_size", &self.page_size)?;
        }
        if !self.page_token.is_empty() {
            struct_ser.serialize_field("page_token", &self.page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAppStateSlotsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "app_id",
            "appId",
            "bundle_digest",
            "bundleDigest",
            "label_query",
            "labelQuery",
            "conflicts_only",
            "conflictsOnly",
            "page_size",
            "pageSize",
            "page_token",
            "pageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            AppId,
            BundleDigest,
            LabelQuery,
            ConflictsOnly,
            PageSize,
            PageToken,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
                            "bundleDigest" | "bundle_digest" => Ok(GeneratedField::BundleDigest),
                            "labelQuery" | "label_query" => Ok(GeneratedField::LabelQuery),
                            "conflictsOnly" | "conflicts_only" => Ok(GeneratedField::ConflictsOnly),
                            "pageSize" | "page_size" => Ok(GeneratedField::PageSize),
                            "pageToken" | "page_token" => Ok(GeneratedField::PageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListAppStateSlotsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListAppStateSlotsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAppStateSlotsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut app_id__ = None;
                let mut bundle_digest__ = None;
                let mut label_query__ = None;
                let mut conflicts_only__ = None;
                let mut page_size__ = None;
                let mut page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BundleDigest => {
                            if bundle_digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bundleDigest"));
                            }
                            bundle_digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LabelQuery => {
                            if label_query__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labelQuery"));
                            }
                            label_query__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ConflictsOnly => {
                            if conflicts_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("conflictsOnly"));
                            }
                            conflicts_only__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PageSize => {
                            if page_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageSize"));
                            }
                            page_size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PageToken => {
                            if page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageToken"));
                            }
                            page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListAppStateSlotsRequest {
                    project_id: project_id__.unwrap_or_default(),
                    app_id: app_id__.unwrap_or_default(),
                    bundle_digest: bundle_digest__.unwrap_or_default(),
                    label_query: label_query__.unwrap_or_default(),
                    conflicts_only: conflicts_only__.unwrap_or_default(),
                    page_size: page_size__.unwrap_or_default(),
                    page_token: page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListAppStateSlotsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAppStateSlotsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.slots.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListAppStateSlotsResponse", len)?;
        if !self.slots.is_empty() {
            struct_ser.serialize_field("slots", &self.slots)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAppStateSlotsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "slots",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Slots,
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
                            "slots" => Ok(GeneratedField::Slots),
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
            type Value = ListAppStateSlotsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListAppStateSlotsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAppStateSlotsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut slots__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Slots => {
                            if slots__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slots"));
                            }
                            slots__ = Some(map_.next_value()?);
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
                Ok(ListAppStateSlotsResponse {
                    slots: slots__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListAppStateSlotsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAppStateSnapshotsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.slot_id.is_empty() {
            len += 1;
        }
        if self.conflicts_only {
            len += 1;
        }
        if self.page_size != 0 {
            len += 1;
        }
        if !self.page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListAppStateSnapshotsRequest", len)?;
        if !self.slot_id.is_empty() {
            struct_ser.serialize_field("slot_id", &self.slot_id)?;
        }
        if self.conflicts_only {
            struct_ser.serialize_field("conflicts_only", &self.conflicts_only)?;
        }
        if self.page_size != 0 {
            struct_ser.serialize_field("page_size", &self.page_size)?;
        }
        if !self.page_token.is_empty() {
            struct_ser.serialize_field("page_token", &self.page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAppStateSnapshotsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "slot_id",
            "slotId",
            "conflicts_only",
            "conflictsOnly",
            "page_size",
            "pageSize",
            "page_token",
            "pageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SlotId,
            ConflictsOnly,
            PageSize,
            PageToken,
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
                            "slotId" | "slot_id" => Ok(GeneratedField::SlotId),
                            "conflictsOnly" | "conflicts_only" => Ok(GeneratedField::ConflictsOnly),
                            "pageSize" | "page_size" => Ok(GeneratedField::PageSize),
                            "pageToken" | "page_token" => Ok(GeneratedField::PageToken),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListAppStateSnapshotsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListAppStateSnapshotsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAppStateSnapshotsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut slot_id__ = None;
                let mut conflicts_only__ = None;
                let mut page_size__ = None;
                let mut page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SlotId => {
                            if slot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slotId"));
                            }
                            slot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ConflictsOnly => {
                            if conflicts_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("conflictsOnly"));
                            }
                            conflicts_only__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PageSize => {
                            if page_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageSize"));
                            }
                            page_size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PageToken => {
                            if page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageToken"));
                            }
                            page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListAppStateSnapshotsRequest {
                    slot_id: slot_id__.unwrap_or_default(),
                    conflicts_only: conflicts_only__.unwrap_or_default(),
                    page_size: page_size__.unwrap_or_default(),
                    page_token: page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListAppStateSnapshotsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAppStateSnapshotsResponse {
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
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListAppStateSnapshotsResponse", len)?;
        if !self.snapshots.is_empty() {
            struct_ser.serialize_field("snapshots", &self.snapshots)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAppStateSnapshotsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshots",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Snapshots,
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
                            "snapshots" => Ok(GeneratedField::Snapshots),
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
            type Value = ListAppStateSnapshotsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListAppStateSnapshotsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAppStateSnapshotsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshots__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Snapshots => {
                            if snapshots__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshots"));
                            }
                            snapshots__ = Some(map_.next_value()?);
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
                Ok(ListAppStateSnapshotsResponse {
                    snapshots: snapshots__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListAppStateSnapshotsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListCiChecksResponse {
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
        if !self.upstream.is_empty() {
            len += 1;
        }
        if !self.sha.is_empty() {
            len += 1;
        }
        if self.pr != 0 {
            len += 1;
        }
        if self.summary.is_some() {
            len += 1;
        }
        if !self.checks.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListCiChecksResponse", len)?;
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if !self.upstream.is_empty() {
            struct_ser.serialize_field("upstream", &self.upstream)?;
        }
        if !self.sha.is_empty() {
            struct_ser.serialize_field("sha", &self.sha)?;
        }
        if self.pr != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("pr", ToString::to_string(&self.pr).as_str())?;
        }
        if let Some(v) = self.summary.as_ref() {
            struct_ser.serialize_field("summary", v)?;
        }
        if !self.checks.is_empty() {
            struct_ser.serialize_field("checks", &self.checks)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListCiChecksResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "repo",
            "upstream",
            "sha",
            "pr",
            "summary",
            "checks",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Repo,
            Upstream,
            Sha,
            Pr,
            Summary,
            Checks,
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
                            "upstream" => Ok(GeneratedField::Upstream),
                            "sha" => Ok(GeneratedField::Sha),
                            "pr" => Ok(GeneratedField::Pr),
                            "summary" => Ok(GeneratedField::Summary),
                            "checks" => Ok(GeneratedField::Checks),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListCiChecksResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListCiChecksResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListCiChecksResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut repo__ = None;
                let mut upstream__ = None;
                let mut sha__ = None;
                let mut pr__ = None;
                let mut summary__ = None;
                let mut checks__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Upstream => {
                            if upstream__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstream"));
                            }
                            upstream__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sha => {
                            if sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha"));
                            }
                            sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Pr => {
                            if pr__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pr"));
                            }
                            pr__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Summary => {
                            if summary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("summary"));
                            }
                            summary__ = map_.next_value()?;
                        }
                        GeneratedField::Checks => {
                            if checks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("checks"));
                            }
                            checks__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListCiChecksResponse {
                    repo: repo__.unwrap_or_default(),
                    upstream: upstream__.unwrap_or_default(),
                    sha: sha__.unwrap_or_default(),
                    pr: pr__.unwrap_or_default(),
                    summary: summary__,
                    checks: checks__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListCiChecksResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListPromotedWebBundlesRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_ids.is_empty() {
            len += 1;
        }
        if !self.title_query.is_empty() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if self.page_size != 0 {
            len += 1;
        }
        if !self.page_token.is_empty() {
            len += 1;
        }
        if self.all_projects {
            len += 1;
        }
        if !self.team_ids.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListPromotedWebBundlesRequest", len)?;
        if !self.project_ids.is_empty() {
            struct_ser.serialize_field("project_ids", &self.project_ids)?;
        }
        if !self.title_query.is_empty() {
            struct_ser.serialize_field("title_query", &self.title_query)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if self.page_size != 0 {
            struct_ser.serialize_field("page_size", &self.page_size)?;
        }
        if !self.page_token.is_empty() {
            struct_ser.serialize_field("page_token", &self.page_token)?;
        }
        if self.all_projects {
            struct_ser.serialize_field("all_projects", &self.all_projects)?;
        }
        if !self.team_ids.is_empty() {
            struct_ser.serialize_field("team_ids", &self.team_ids)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListPromotedWebBundlesRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_ids",
            "projectIds",
            "title_query",
            "titleQuery",
            "channel",
            "page_size",
            "pageSize",
            "page_token",
            "pageToken",
            "all_projects",
            "allProjects",
            "team_ids",
            "teamIds",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectIds,
            TitleQuery,
            Channel,
            PageSize,
            PageToken,
            AllProjects,
            TeamIds,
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
                            "projectIds" | "project_ids" => Ok(GeneratedField::ProjectIds),
                            "titleQuery" | "title_query" => Ok(GeneratedField::TitleQuery),
                            "channel" => Ok(GeneratedField::Channel),
                            "pageSize" | "page_size" => Ok(GeneratedField::PageSize),
                            "pageToken" | "page_token" => Ok(GeneratedField::PageToken),
                            "allProjects" | "all_projects" => Ok(GeneratedField::AllProjects),
                            "teamIds" | "team_ids" => Ok(GeneratedField::TeamIds),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListPromotedWebBundlesRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListPromotedWebBundlesRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListPromotedWebBundlesRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_ids__ = None;
                let mut title_query__ = None;
                let mut channel__ = None;
                let mut page_size__ = None;
                let mut page_token__ = None;
                let mut all_projects__ = None;
                let mut team_ids__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ProjectIds => {
                            if project_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectIds"));
                            }
                            project_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TitleQuery => {
                            if title_query__.is_some() {
                                return Err(serde::de::Error::duplicate_field("titleQuery"));
                            }
                            title_query__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PageSize => {
                            if page_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageSize"));
                            }
                            page_size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PageToken => {
                            if page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageToken"));
                            }
                            page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllProjects => {
                            if all_projects__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allProjects"));
                            }
                            all_projects__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamIds => {
                            if team_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamIds"));
                            }
                            team_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListPromotedWebBundlesRequest {
                    project_ids: project_ids__.unwrap_or_default(),
                    title_query: title_query__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    page_size: page_size__.unwrap_or_default(),
                    page_token: page_token__.unwrap_or_default(),
                    all_projects: all_projects__.unwrap_or_default(),
                    team_ids: team_ids__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListPromotedWebBundlesRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListPromotedWebBundlesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.bundles.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListPromotedWebBundlesResponse", len)?;
        if !self.bundles.is_empty() {
            struct_ser.serialize_field("bundles", &self.bundles)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListPromotedWebBundlesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "bundles",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Bundles,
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
                            "bundles" => Ok(GeneratedField::Bundles),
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
            type Value = ListPromotedWebBundlesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListPromotedWebBundlesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListPromotedWebBundlesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut bundles__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Bundles => {
                            if bundles__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bundles"));
                            }
                            bundles__ = Some(map_.next_value()?);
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
                Ok(ListPromotedWebBundlesResponse {
                    bundles: bundles__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListPromotedWebBundlesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListSettingChangesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.changes.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListSettingChangesResponse", len)?;
        if !self.changes.is_empty() {
            struct_ser.serialize_field("changes", &self.changes)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListSettingChangesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "changes",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Changes,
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
                            "changes" => Ok(GeneratedField::Changes),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListSettingChangesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListSettingChangesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListSettingChangesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut changes__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Changes => {
                            if changes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("changes"));
                            }
                            changes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListSettingChangesResponse {
                    changes: changes__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListSettingChangesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListSettingsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.settings.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListSettingsResponse", len)?;
        if !self.settings.is_empty() {
            struct_ser.serialize_field("settings", &self.settings)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListSettingsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "settings",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Settings,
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
                            "settings" => Ok(GeneratedField::Settings),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListSettingsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListSettingsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListSettingsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut settings__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Settings => {
                            if settings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("settings"));
                            }
                            settings__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListSettingsResponse {
                    settings: settings__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListSettingsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListUpstreamPullRequestsResponse {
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
        if !self.upstream.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.pull_requests.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListUpstreamPullRequestsResponse", len)?;
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if !self.upstream.is_empty() {
            struct_ser.serialize_field("upstream", &self.upstream)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.pull_requests.is_empty() {
            struct_ser.serialize_field("pull_requests", &self.pull_requests)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListUpstreamPullRequestsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "repo",
            "upstream",
            "state",
            "pull_requests",
            "pullRequests",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Repo,
            Upstream,
            State,
            PullRequests,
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
                            "upstream" => Ok(GeneratedField::Upstream),
                            "state" => Ok(GeneratedField::State),
                            "pullRequests" | "pull_requests" => Ok(GeneratedField::PullRequests),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListUpstreamPullRequestsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListUpstreamPullRequestsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListUpstreamPullRequestsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut repo__ = None;
                let mut upstream__ = None;
                let mut state__ = None;
                let mut pull_requests__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Upstream => {
                            if upstream__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstream"));
                            }
                            upstream__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PullRequests => {
                            if pull_requests__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pullRequests"));
                            }
                            pull_requests__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListUpstreamPullRequestsResponse {
                    repo: repo__.unwrap_or_default(),
                    upstream: upstream__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    pull_requests: pull_requests__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListUpstreamPullRequestsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListWebBundleBuildsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.game_id.is_empty() {
            len += 1;
        }
        if self.page_size != 0 {
            len += 1;
        }
        if !self.page_token.is_empty() {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListWebBundleBuildsRequest", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.game_id.is_empty() {
            struct_ser.serialize_field("game_id", &self.game_id)?;
        }
        if self.page_size != 0 {
            struct_ser.serialize_field("page_size", &self.page_size)?;
        }
        if !self.page_token.is_empty() {
            struct_ser.serialize_field("page_token", &self.page_token)?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListWebBundleBuildsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "game_id",
            "gameId",
            "page_size",
            "pageSize",
            "page_token",
            "pageToken",
            "app_id",
            "appId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            GameId,
            PageSize,
            PageToken,
            AppId,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "gameId" | "game_id" => Ok(GeneratedField::GameId),
                            "pageSize" | "page_size" => Ok(GeneratedField::PageSize),
                            "pageToken" | "page_token" => Ok(GeneratedField::PageToken),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListWebBundleBuildsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListWebBundleBuildsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListWebBundleBuildsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut game_id__ = None;
                let mut page_size__ = None;
                let mut page_token__ = None;
                let mut app_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::PageSize => {
                            if page_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageSize"));
                            }
                            page_size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PageToken => {
                            if page_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pageToken"));
                            }
                            page_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListWebBundleBuildsRequest {
                    project_id: project_id__.unwrap_or_default(),
                    game_id: game_id__.unwrap_or_default(),
                    page_size: page_size__.unwrap_or_default(),
                    page_token: page_token__.unwrap_or_default(),
                    app_id: app_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListWebBundleBuildsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListWebBundleBuildsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.builds.is_empty() {
            len += 1;
        }
        if !self.next_page_token.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ListWebBundleBuildsResponse", len)?;
        if !self.builds.is_empty() {
            struct_ser.serialize_field("builds", &self.builds)?;
        }
        if !self.next_page_token.is_empty() {
            struct_ser.serialize_field("next_page_token", &self.next_page_token)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListWebBundleBuildsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "builds",
            "next_page_token",
            "nextPageToken",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Builds,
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
                            "builds" => Ok(GeneratedField::Builds),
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
            type Value = ListWebBundleBuildsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ListWebBundleBuildsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListWebBundleBuildsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut builds__ = None;
                let mut next_page_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Builds => {
                            if builds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("builds"));
                            }
                            builds__ = Some(map_.next_value()?);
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
                Ok(ListWebBundleBuildsResponse {
                    builds: builds__.unwrap_or_default(),
                    next_page_token: next_page_token__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ListWebBundleBuildsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for LoadAppStateFileRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.grant.is_some() {
            len += 1;
        }
        if !self.snapshot_id.is_empty() {
            len += 1;
        }
        if !self.sha256.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.LoadAppStateFileRequest", len)?;
        if let Some(v) = self.grant.as_ref() {
            struct_ser.serialize_field("grant", v)?;
        }
        if !self.snapshot_id.is_empty() {
            struct_ser.serialize_field("snapshot_id", &self.snapshot_id)?;
        }
        if !self.sha256.is_empty() {
            struct_ser.serialize_field("sha256", &self.sha256)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for LoadAppStateFileRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "grant",
            "snapshot_id",
            "snapshotId",
            "sha256",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Grant,
            SnapshotId,
            Sha256,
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
                            "grant" => Ok(GeneratedField::Grant),
                            "snapshotId" | "snapshot_id" => Ok(GeneratedField::SnapshotId),
                            "sha256" => Ok(GeneratedField::Sha256),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = LoadAppStateFileRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.LoadAppStateFileRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<LoadAppStateFileRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut grant__ = None;
                let mut snapshot_id__ = None;
                let mut sha256__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Grant => {
                            if grant__.is_some() {
                                return Err(serde::de::Error::duplicate_field("grant"));
                            }
                            grant__ = map_.next_value()?;
                        }
                        GeneratedField::SnapshotId => {
                            if snapshot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotId"));
                            }
                            snapshot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sha256 => {
                            if sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha256"));
                            }
                            sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(LoadAppStateFileRequest {
                    grant: grant__,
                    snapshot_id: snapshot_id__.unwrap_or_default(),
                    sha256: sha256__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.LoadAppStateFileRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for LoadAppStateFileResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let len = 0;
        let struct_ser = serializer.serialize_struct("workfort.combine.v1.LoadAppStateFileResponse", len)?;
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for LoadAppStateFileResponse {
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
            type Value = LoadAppStateFileResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.LoadAppStateFileResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<LoadAppStateFileResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                while map_.next_key::<GeneratedField>()?.is_some() {
                    let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                }
                Ok(LoadAppStateFileResponse {
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.LoadAppStateFileResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for LoadAppStateRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.grant.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.LoadAppStateRequest", len)?;
        if let Some(v) = self.grant.as_ref() {
            struct_ser.serialize_field("grant", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for LoadAppStateRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "grant",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Grant,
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
                            "grant" => Ok(GeneratedField::Grant),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = LoadAppStateRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.LoadAppStateRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<LoadAppStateRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut grant__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Grant => {
                            if grant__.is_some() {
                                return Err(serde::de::Error::duplicate_field("grant"));
                            }
                            grant__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(LoadAppStateRequest {
                    grant: grant__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.LoadAppStateRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for LoadAppStateResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.snapshot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.LoadAppStateResponse", len)?;
        if let Some(v) = self.snapshot.as_ref() {
            struct_ser.serialize_field("snapshot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for LoadAppStateResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Snapshot,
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
                            "snapshot" => Ok(GeneratedField::Snapshot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = LoadAppStateResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.LoadAppStateResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<LoadAppStateResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Snapshot => {
                            if snapshot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshot"));
                            }
                            snapshot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(LoadAppStateResponse {
                    snapshot: snapshot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.LoadAppStateResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MergeUpstreamPullRequestRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.head_sha.is_empty() {
            len += 1;
        }
        if !self.merge_method.is_empty() {
            len += 1;
        }
        if !self.commit_title.is_empty() {
            len += 1;
        }
        if !self.commit_message.is_empty() {
            len += 1;
        }
        if self.delete_branch {
            len += 1;
        }
        if !self.on_behalf_of.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.MergeUpstreamPullRequestRequest", len)?;
        if !self.head_sha.is_empty() {
            struct_ser.serialize_field("head_sha", &self.head_sha)?;
        }
        if !self.merge_method.is_empty() {
            struct_ser.serialize_field("merge_method", &self.merge_method)?;
        }
        if !self.commit_title.is_empty() {
            struct_ser.serialize_field("commit_title", &self.commit_title)?;
        }
        if !self.commit_message.is_empty() {
            struct_ser.serialize_field("commit_message", &self.commit_message)?;
        }
        if self.delete_branch {
            struct_ser.serialize_field("delete_branch", &self.delete_branch)?;
        }
        if !self.on_behalf_of.is_empty() {
            struct_ser.serialize_field("on_behalf_of", &self.on_behalf_of)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MergeUpstreamPullRequestRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "head_sha",
            "headSha",
            "merge_method",
            "mergeMethod",
            "commit_title",
            "commitTitle",
            "commit_message",
            "commitMessage",
            "delete_branch",
            "deleteBranch",
            "on_behalf_of",
            "onBehalfOf",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            HeadSha,
            MergeMethod,
            CommitTitle,
            CommitMessage,
            DeleteBranch,
            OnBehalfOf,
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
                            "headSha" | "head_sha" => Ok(GeneratedField::HeadSha),
                            "mergeMethod" | "merge_method" => Ok(GeneratedField::MergeMethod),
                            "commitTitle" | "commit_title" => Ok(GeneratedField::CommitTitle),
                            "commitMessage" | "commit_message" => Ok(GeneratedField::CommitMessage),
                            "deleteBranch" | "delete_branch" => Ok(GeneratedField::DeleteBranch),
                            "onBehalfOf" | "on_behalf_of" => Ok(GeneratedField::OnBehalfOf),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MergeUpstreamPullRequestRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.MergeUpstreamPullRequestRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MergeUpstreamPullRequestRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut head_sha__ = None;
                let mut merge_method__ = None;
                let mut commit_title__ = None;
                let mut commit_message__ = None;
                let mut delete_branch__ = None;
                let mut on_behalf_of__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::HeadSha => {
                            if head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headSha"));
                            }
                            head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MergeMethod => {
                            if merge_method__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeMethod"));
                            }
                            merge_method__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CommitTitle => {
                            if commit_title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commitTitle"));
                            }
                            commit_title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CommitMessage => {
                            if commit_message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commitMessage"));
                            }
                            commit_message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DeleteBranch => {
                            if delete_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deleteBranch"));
                            }
                            delete_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OnBehalfOf => {
                            if on_behalf_of__.is_some() {
                                return Err(serde::de::Error::duplicate_field("onBehalfOf"));
                            }
                            on_behalf_of__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MergeUpstreamPullRequestRequest {
                    head_sha: head_sha__.unwrap_or_default(),
                    merge_method: merge_method__.unwrap_or_default(),
                    commit_title: commit_title__.unwrap_or_default(),
                    commit_message: commit_message__.unwrap_or_default(),
                    delete_branch: delete_branch__.unwrap_or_default(),
                    on_behalf_of: on_behalf_of__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.MergeUpstreamPullRequestRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MergeUpstreamPullRequestResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.sha.is_empty() {
            len += 1;
        }
        if self.merged {
            len += 1;
        }
        if self.already_merged {
            len += 1;
        }
        if !self.message.is_empty() {
            len += 1;
        }
        if !self.repo.is_empty() {
            len += 1;
        }
        if !self.upstream.is_empty() {
            len += 1;
        }
        if self.number != 0 {
            len += 1;
        }
        if !self.merge_method.is_empty() {
            len += 1;
        }
        if !self.target_branch.is_empty() {
            len += 1;
        }
        if self.base_synced {
            len += 1;
        }
        if self.branch_deleted {
            len += 1;
        }
        if !self.branch_delete_warning.is_empty() {
            len += 1;
        }
        if !self.local_pull_requests_merged.is_empty() {
            len += 1;
        }
        if self.local_branch_deleted {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.MergeUpstreamPullRequestResponse", len)?;
        if !self.sha.is_empty() {
            struct_ser.serialize_field("sha", &self.sha)?;
        }
        if self.merged {
            struct_ser.serialize_field("merged", &self.merged)?;
        }
        if self.already_merged {
            struct_ser.serialize_field("already_merged", &self.already_merged)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if !self.upstream.is_empty() {
            struct_ser.serialize_field("upstream", &self.upstream)?;
        }
        if self.number != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("number", ToString::to_string(&self.number).as_str())?;
        }
        if !self.merge_method.is_empty() {
            struct_ser.serialize_field("merge_method", &self.merge_method)?;
        }
        if !self.target_branch.is_empty() {
            struct_ser.serialize_field("target_branch", &self.target_branch)?;
        }
        if self.base_synced {
            struct_ser.serialize_field("base_synced", &self.base_synced)?;
        }
        if self.branch_deleted {
            struct_ser.serialize_field("branch_deleted", &self.branch_deleted)?;
        }
        if !self.branch_delete_warning.is_empty() {
            struct_ser.serialize_field("branch_delete_warning", &self.branch_delete_warning)?;
        }
        if !self.local_pull_requests_merged.is_empty() {
            struct_ser.serialize_field("local_pull_requests_merged", &self.local_pull_requests_merged.iter().map(ToString::to_string).collect::<Vec<_>>())?;
        }
        if self.local_branch_deleted {
            struct_ser.serialize_field("local_branch_deleted", &self.local_branch_deleted)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MergeUpstreamPullRequestResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sha",
            "merged",
            "already_merged",
            "alreadyMerged",
            "message",
            "repo",
            "upstream",
            "number",
            "merge_method",
            "mergeMethod",
            "target_branch",
            "targetBranch",
            "base_synced",
            "baseSynced",
            "branch_deleted",
            "branchDeleted",
            "branch_delete_warning",
            "branchDeleteWarning",
            "local_pull_requests_merged",
            "localPullRequestsMerged",
            "local_branch_deleted",
            "localBranchDeleted",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Sha,
            Merged,
            AlreadyMerged,
            Message,
            Repo,
            Upstream,
            Number,
            MergeMethod,
            TargetBranch,
            BaseSynced,
            BranchDeleted,
            BranchDeleteWarning,
            LocalPullRequestsMerged,
            LocalBranchDeleted,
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
                            "sha" => Ok(GeneratedField::Sha),
                            "merged" => Ok(GeneratedField::Merged),
                            "alreadyMerged" | "already_merged" => Ok(GeneratedField::AlreadyMerged),
                            "message" => Ok(GeneratedField::Message),
                            "repo" => Ok(GeneratedField::Repo),
                            "upstream" => Ok(GeneratedField::Upstream),
                            "number" => Ok(GeneratedField::Number),
                            "mergeMethod" | "merge_method" => Ok(GeneratedField::MergeMethod),
                            "targetBranch" | "target_branch" => Ok(GeneratedField::TargetBranch),
                            "baseSynced" | "base_synced" => Ok(GeneratedField::BaseSynced),
                            "branchDeleted" | "branch_deleted" => Ok(GeneratedField::BranchDeleted),
                            "branchDeleteWarning" | "branch_delete_warning" => Ok(GeneratedField::BranchDeleteWarning),
                            "localPullRequestsMerged" | "local_pull_requests_merged" => Ok(GeneratedField::LocalPullRequestsMerged),
                            "localBranchDeleted" | "local_branch_deleted" => Ok(GeneratedField::LocalBranchDeleted),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MergeUpstreamPullRequestResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.MergeUpstreamPullRequestResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MergeUpstreamPullRequestResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut sha__ = None;
                let mut merged__ = None;
                let mut already_merged__ = None;
                let mut message__ = None;
                let mut repo__ = None;
                let mut upstream__ = None;
                let mut number__ = None;
                let mut merge_method__ = None;
                let mut target_branch__ = None;
                let mut base_synced__ = None;
                let mut branch_deleted__ = None;
                let mut branch_delete_warning__ = None;
                let mut local_pull_requests_merged__ = None;
                let mut local_branch_deleted__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Sha => {
                            if sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha"));
                            }
                            sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Merged => {
                            if merged__.is_some() {
                                return Err(serde::de::Error::duplicate_field("merged"));
                            }
                            merged__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AlreadyMerged => {
                            if already_merged__.is_some() {
                                return Err(serde::de::Error::duplicate_field("alreadyMerged"));
                            }
                            already_merged__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Upstream => {
                            if upstream__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstream"));
                            }
                            upstream__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MergeMethod => {
                            if merge_method__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeMethod"));
                            }
                            merge_method__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetBranch => {
                            if target_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetBranch"));
                            }
                            target_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BaseSynced => {
                            if base_synced__.is_some() {
                                return Err(serde::de::Error::duplicate_field("baseSynced"));
                            }
                            base_synced__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BranchDeleted => {
                            if branch_deleted__.is_some() {
                                return Err(serde::de::Error::duplicate_field("branchDeleted"));
                            }
                            branch_deleted__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BranchDeleteWarning => {
                            if branch_delete_warning__.is_some() {
                                return Err(serde::de::Error::duplicate_field("branchDeleteWarning"));
                            }
                            branch_delete_warning__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LocalPullRequestsMerged => {
                            if local_pull_requests_merged__.is_some() {
                                return Err(serde::de::Error::duplicate_field("localPullRequestsMerged"));
                            }
                            local_pull_requests_merged__ = 
                                Some(map_.next_value::<Vec<::pbjson::private::NumberDeserialize<_>>>()?
                                    .into_iter().map(|x| x.0).collect())
                            ;
                        }
                        GeneratedField::LocalBranchDeleted => {
                            if local_branch_deleted__.is_some() {
                                return Err(serde::de::Error::duplicate_field("localBranchDeleted"));
                            }
                            local_branch_deleted__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(MergeUpstreamPullRequestResponse {
                    sha: sha__.unwrap_or_default(),
                    merged: merged__.unwrap_or_default(),
                    already_merged: already_merged__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    repo: repo__.unwrap_or_default(),
                    upstream: upstream__.unwrap_or_default(),
                    number: number__.unwrap_or_default(),
                    merge_method: merge_method__.unwrap_or_default(),
                    target_branch: target_branch__.unwrap_or_default(),
                    base_synced: base_synced__.unwrap_or_default(),
                    branch_deleted: branch_deleted__.unwrap_or_default(),
                    branch_delete_warning: branch_delete_warning__.unwrap_or_default(),
                    local_pull_requests_merged: local_pull_requests_merged__.unwrap_or_default(),
                    local_branch_deleted: local_branch_deleted__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.MergeUpstreamPullRequestResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PromoteWebBundleRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.target.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PromoteWebBundleRequest", len)?;
        if let Some(v) = self.target.as_ref() {
            struct_ser.serialize_field("target", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PromoteWebBundleRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "target",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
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
            type Value = PromoteWebBundleRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PromoteWebBundleRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PromoteWebBundleRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut target__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Target => {
                            if target__.is_some() {
                                return Err(serde::de::Error::duplicate_field("target"));
                            }
                            target__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PromoteWebBundleRequest {
                    target: target__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PromoteWebBundleRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PromoteWebBundleResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.promotion.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PromoteWebBundleResponse", len)?;
        if let Some(v) = self.promotion.as_ref() {
            struct_ser.serialize_field("promotion", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PromoteWebBundleResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "promotion",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Promotion,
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
                            "promotion" => Ok(GeneratedField::Promotion),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PromoteWebBundleResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PromoteWebBundleResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PromoteWebBundleResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut promotion__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Promotion => {
                            if promotion__.is_some() {
                                return Err(serde::de::Error::duplicate_field("promotion"));
                            }
                            promotion__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PromoteWebBundleResponse {
                    promotion: promotion__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PromoteWebBundleResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PromotedWebBundle {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.promotion.is_some() {
            len += 1;
        }
        if self.launch.is_some() {
            len += 1;
        }
        if !self.visibility.is_empty() {
            len += 1;
        }
        if !self.project_name.is_empty() {
            len += 1;
        }
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.team_display_name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PromotedWebBundle", len)?;
        if let Some(v) = self.promotion.as_ref() {
            struct_ser.serialize_field("promotion", v)?;
        }
        if let Some(v) = self.launch.as_ref() {
            struct_ser.serialize_field("launch", v)?;
        }
        if !self.visibility.is_empty() {
            struct_ser.serialize_field("visibility", &self.visibility)?;
        }
        if !self.project_name.is_empty() {
            struct_ser.serialize_field("project_name", &self.project_name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.team_display_name.is_empty() {
            struct_ser.serialize_field("team_display_name", &self.team_display_name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PromotedWebBundle {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "promotion",
            "launch",
            "visibility",
            "project_name",
            "projectName",
            "team_id",
            "teamId",
            "team_display_name",
            "teamDisplayName",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Promotion,
            Launch,
            Visibility,
            ProjectName,
            TeamId,
            TeamDisplayName,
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
                            "promotion" => Ok(GeneratedField::Promotion),
                            "launch" => Ok(GeneratedField::Launch),
                            "visibility" => Ok(GeneratedField::Visibility),
                            "projectName" | "project_name" => Ok(GeneratedField::ProjectName),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "teamDisplayName" | "team_display_name" => Ok(GeneratedField::TeamDisplayName),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PromotedWebBundle;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PromotedWebBundle")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PromotedWebBundle, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut promotion__ = None;
                let mut launch__ = None;
                let mut visibility__ = None;
                let mut project_name__ = None;
                let mut team_id__ = None;
                let mut team_display_name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Promotion => {
                            if promotion__.is_some() {
                                return Err(serde::de::Error::duplicate_field("promotion"));
                            }
                            promotion__ = map_.next_value()?;
                        }
                        GeneratedField::Launch => {
                            if launch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("launch"));
                            }
                            launch__ = map_.next_value()?;
                        }
                        GeneratedField::Visibility => {
                            if visibility__.is_some() {
                                return Err(serde::de::Error::duplicate_field("visibility"));
                            }
                            visibility__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectName => {
                            if project_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectName"));
                            }
                            project_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamDisplayName => {
                            if team_display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamDisplayName"));
                            }
                            team_display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PromotedWebBundle {
                    promotion: promotion__,
                    launch: launch__,
                    visibility: visibility__.unwrap_or_default(),
                    project_name: project_name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    team_display_name: team_display_name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PromotedWebBundle", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PublishBranchRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.branch.is_empty() {
            len += 1;
        }
        if !self.upstream_branch.is_empty() {
            len += 1;
        }
        if self.dry_run {
            len += 1;
        }
        if self.force_with_lease.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PublishBranchRequest", len)?;
        if !self.branch.is_empty() {
            struct_ser.serialize_field("branch", &self.branch)?;
        }
        if !self.upstream_branch.is_empty() {
            struct_ser.serialize_field("upstream_branch", &self.upstream_branch)?;
        }
        if self.dry_run {
            struct_ser.serialize_field("dry_run", &self.dry_run)?;
        }
        if let Some(v) = self.force_with_lease.as_ref() {
            struct_ser.serialize_field("force_with_lease", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PublishBranchRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "branch",
            "upstream_branch",
            "upstreamBranch",
            "dry_run",
            "dryRun",
            "force_with_lease",
            "forceWithLease",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Branch,
            UpstreamBranch,
            DryRun,
            ForceWithLease,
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
                            "branch" => Ok(GeneratedField::Branch),
                            "upstreamBranch" | "upstream_branch" => Ok(GeneratedField::UpstreamBranch),
                            "dryRun" | "dry_run" => Ok(GeneratedField::DryRun),
                            "forceWithLease" | "force_with_lease" => Ok(GeneratedField::ForceWithLease),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PublishBranchRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PublishBranchRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PublishBranchRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut branch__ = None;
                let mut upstream_branch__ = None;
                let mut dry_run__ = None;
                let mut force_with_lease__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Branch => {
                            if branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("branch"));
                            }
                            branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpstreamBranch => {
                            if upstream_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstreamBranch"));
                            }
                            upstream_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DryRun => {
                            if dry_run__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dryRun"));
                            }
                            dry_run__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ForceWithLease => {
                            if force_with_lease__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forceWithLease"));
                            }
                            force_with_lease__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PublishBranchRequest {
                    branch: branch__.unwrap_or_default(),
                    upstream_branch: upstream_branch__.unwrap_or_default(),
                    dry_run: dry_run__.unwrap_or_default(),
                    force_with_lease: force_with_lease__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PublishBranchRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PublishBranchResponse {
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
        if !self.branch.is_empty() {
            len += 1;
        }
        if !self.upstream_branch.is_empty() {
            len += 1;
        }
        if !self.commit.is_empty() {
            len += 1;
        }
        if !self.upstream_url.is_empty() {
            len += 1;
        }
        if self.dry_run {
            len += 1;
        }
        if self.pushed {
            len += 1;
        }
        if self.forced {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PublishBranchResponse", len)?;
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if !self.branch.is_empty() {
            struct_ser.serialize_field("branch", &self.branch)?;
        }
        if !self.upstream_branch.is_empty() {
            struct_ser.serialize_field("upstream_branch", &self.upstream_branch)?;
        }
        if !self.commit.is_empty() {
            struct_ser.serialize_field("commit", &self.commit)?;
        }
        if !self.upstream_url.is_empty() {
            struct_ser.serialize_field("upstream_url", &self.upstream_url)?;
        }
        if self.dry_run {
            struct_ser.serialize_field("dry_run", &self.dry_run)?;
        }
        if self.pushed {
            struct_ser.serialize_field("pushed", &self.pushed)?;
        }
        if self.forced {
            struct_ser.serialize_field("forced", &self.forced)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PublishBranchResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "repo",
            "branch",
            "upstream_branch",
            "upstreamBranch",
            "commit",
            "upstream_url",
            "upstreamUrl",
            "dry_run",
            "dryRun",
            "pushed",
            "forced",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Repo,
            Branch,
            UpstreamBranch,
            Commit,
            UpstreamUrl,
            DryRun,
            Pushed,
            Forced,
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
                            "branch" => Ok(GeneratedField::Branch),
                            "upstreamBranch" | "upstream_branch" => Ok(GeneratedField::UpstreamBranch),
                            "commit" => Ok(GeneratedField::Commit),
                            "upstreamUrl" | "upstream_url" => Ok(GeneratedField::UpstreamUrl),
                            "dryRun" | "dry_run" => Ok(GeneratedField::DryRun),
                            "pushed" => Ok(GeneratedField::Pushed),
                            "forced" => Ok(GeneratedField::Forced),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PublishBranchResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PublishBranchResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PublishBranchResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut repo__ = None;
                let mut branch__ = None;
                let mut upstream_branch__ = None;
                let mut commit__ = None;
                let mut upstream_url__ = None;
                let mut dry_run__ = None;
                let mut pushed__ = None;
                let mut forced__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Branch => {
                            if branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("branch"));
                            }
                            branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpstreamBranch => {
                            if upstream_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstreamBranch"));
                            }
                            upstream_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commit => {
                            if commit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commit"));
                            }
                            commit__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpstreamUrl => {
                            if upstream_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstreamUrl"));
                            }
                            upstream_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DryRun => {
                            if dry_run__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dryRun"));
                            }
                            dry_run__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Pushed => {
                            if pushed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pushed"));
                            }
                            pushed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Forced => {
                            if forced__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forced"));
                            }
                            forced__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PublishBranchResponse {
                    repo: repo__.unwrap_or_default(),
                    branch: branch__.unwrap_or_default(),
                    upstream_branch: upstream_branch__.unwrap_or_default(),
                    commit: commit__.unwrap_or_default(),
                    upstream_url: upstream_url__.unwrap_or_default(),
                    dry_run: dry_run__.unwrap_or_default(),
                    pushed: pushed__.unwrap_or_default(),
                    forced: forced__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PublishBranchResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.number != 0 {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.source_branch.is_empty() {
            len += 1;
        }
        if !self.target_branch.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if self.merge_method.is_some() {
            len += 1;
        }
        if self.mergeable.is_some() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.merged_by.is_some() {
            len += 1;
        }
        if self.assignee.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.merged_at.is_some() {
            len += 1;
        }
        if self.closed_at.is_some() {
            len += 1;
        }
        if !self.base_sha.is_empty() {
            len += 1;
        }
        if !self.head_sha.is_empty() {
            len += 1;
        }
        if !self.merge_base_sha.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PullRequest", len)?;
        if self.number != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("number", ToString::to_string(&self.number).as_str())?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.source_branch.is_empty() {
            struct_ser.serialize_field("source_branch", &self.source_branch)?;
        }
        if !self.target_branch.is_empty() {
            struct_ser.serialize_field("target_branch", &self.target_branch)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if let Some(v) = self.merge_method.as_ref() {
            struct_ser.serialize_field("merge_method", v)?;
        }
        if let Some(v) = self.mergeable.as_ref() {
            struct_ser.serialize_field("mergeable", v)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.merged_by.as_ref() {
            struct_ser.serialize_field("merged_by", v)?;
        }
        if let Some(v) = self.assignee.as_ref() {
            struct_ser.serialize_field("assignee", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.merged_at.as_ref() {
            struct_ser.serialize_field("merged_at", v)?;
        }
        if let Some(v) = self.closed_at.as_ref() {
            struct_ser.serialize_field("closed_at", v)?;
        }
        if !self.base_sha.is_empty() {
            struct_ser.serialize_field("base_sha", &self.base_sha)?;
        }
        if !self.head_sha.is_empty() {
            struct_ser.serialize_field("head_sha", &self.head_sha)?;
        }
        if !self.merge_base_sha.is_empty() {
            struct_ser.serialize_field("merge_base_sha", &self.merge_base_sha)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "number",
            "title",
            "body",
            "source_branch",
            "sourceBranch",
            "target_branch",
            "targetBranch",
            "status",
            "merge_method",
            "mergeMethod",
            "mergeable",
            "author",
            "merged_by",
            "mergedBy",
            "assignee",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "merged_at",
            "mergedAt",
            "closed_at",
            "closedAt",
            "base_sha",
            "baseSha",
            "head_sha",
            "headSha",
            "merge_base_sha",
            "mergeBaseSha",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Number,
            Title,
            Body,
            SourceBranch,
            TargetBranch,
            Status,
            MergeMethod,
            Mergeable,
            Author,
            MergedBy,
            Assignee,
            CreatedAt,
            UpdatedAt,
            MergedAt,
            ClosedAt,
            BaseSha,
            HeadSha,
            MergeBaseSha,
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
                            "number" => Ok(GeneratedField::Number),
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "sourceBranch" | "source_branch" => Ok(GeneratedField::SourceBranch),
                            "targetBranch" | "target_branch" => Ok(GeneratedField::TargetBranch),
                            "status" => Ok(GeneratedField::Status),
                            "mergeMethod" | "merge_method" => Ok(GeneratedField::MergeMethod),
                            "mergeable" => Ok(GeneratedField::Mergeable),
                            "author" => Ok(GeneratedField::Author),
                            "mergedBy" | "merged_by" => Ok(GeneratedField::MergedBy),
                            "assignee" => Ok(GeneratedField::Assignee),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "mergedAt" | "merged_at" => Ok(GeneratedField::MergedAt),
                            "closedAt" | "closed_at" => Ok(GeneratedField::ClosedAt),
                            "baseSha" | "base_sha" => Ok(GeneratedField::BaseSha),
                            "headSha" | "head_sha" => Ok(GeneratedField::HeadSha),
                            "mergeBaseSha" | "merge_base_sha" => Ok(GeneratedField::MergeBaseSha),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PullRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PullRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut number__ = None;
                let mut title__ = None;
                let mut body__ = None;
                let mut source_branch__ = None;
                let mut target_branch__ = None;
                let mut status__ = None;
                let mut merge_method__ = None;
                let mut mergeable__ = None;
                let mut author__ = None;
                let mut merged_by__ = None;
                let mut assignee__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut merged_at__ = None;
                let mut closed_at__ = None;
                let mut base_sha__ = None;
                let mut head_sha__ = None;
                let mut merge_base_sha__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourceBranch => {
                            if source_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceBranch"));
                            }
                            source_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetBranch => {
                            if target_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetBranch"));
                            }
                            target_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MergeMethod => {
                            if merge_method__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeMethod"));
                            }
                            merge_method__ = map_.next_value()?;
                        }
                        GeneratedField::Mergeable => {
                            if mergeable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeable"));
                            }
                            mergeable__ = map_.next_value()?;
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::MergedBy => {
                            if merged_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergedBy"));
                            }
                            merged_by__ = map_.next_value()?;
                        }
                        GeneratedField::Assignee => {
                            if assignee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignee"));
                            }
                            assignee__ = map_.next_value()?;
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
                        GeneratedField::MergedAt => {
                            if merged_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergedAt"));
                            }
                            merged_at__ = map_.next_value()?;
                        }
                        GeneratedField::ClosedAt => {
                            if closed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("closedAt"));
                            }
                            closed_at__ = map_.next_value()?;
                        }
                        GeneratedField::BaseSha => {
                            if base_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("baseSha"));
                            }
                            base_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeadSha => {
                            if head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headSha"));
                            }
                            head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MergeBaseSha => {
                            if merge_base_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeBaseSha"));
                            }
                            merge_base_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullRequest {
                    number: number__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    source_branch: source_branch__.unwrap_or_default(),
                    target_branch: target_branch__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    merge_method: merge_method__,
                    mergeable: mergeable__,
                    author: author__,
                    merged_by: merged_by__,
                    assignee: assignee__,
                    created_at: created_at__,
                    updated_at: updated_at__,
                    merged_at: merged_at__,
                    closed_at: closed_at__,
                    base_sha: base_sha__.unwrap_or_default(),
                    head_sha: head_sha__.unwrap_or_default(),
                    merge_base_sha: merge_base_sha__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PullRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullRequestEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.pull_request.is_some() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PullRequestEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.pull_request.as_ref() {
            struct_ser.serialize_field("pull_request", v)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullRequestEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "pull_request",
            "pullRequest",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            PullRequest,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "pullRequest" | "pull_request" => Ok(GeneratedField::PullRequest),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PullRequestEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PullRequestEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullRequestEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut pull_request__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::PullRequest => {
                            if pull_request__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pullRequest"));
                            }
                            pull_request__ = map_.next_value()?;
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullRequestEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    pull_request: pull_request__,
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PullRequestEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullRequestInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.number != 0 {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.source_branch.is_empty() {
            len += 1;
        }
        if !self.target_branch.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if self.merge_method.is_some() {
            len += 1;
        }
        if self.author.is_some() {
            len += 1;
        }
        if self.merged_by.is_some() {
            len += 1;
        }
        if self.assignee.is_some() {
            len += 1;
        }
        if !self.head_sha.is_empty() {
            len += 1;
        }
        if !self.merge_commit_sha.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.merged_at.is_some() {
            len += 1;
        }
        if self.closed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PullRequestInfo", len)?;
        if self.number != 0 {
            struct_ser.serialize_field("number", &self.number)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.source_branch.is_empty() {
            struct_ser.serialize_field("source_branch", &self.source_branch)?;
        }
        if !self.target_branch.is_empty() {
            struct_ser.serialize_field("target_branch", &self.target_branch)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if let Some(v) = self.merge_method.as_ref() {
            struct_ser.serialize_field("merge_method", v)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if let Some(v) = self.merged_by.as_ref() {
            struct_ser.serialize_field("merged_by", v)?;
        }
        if let Some(v) = self.assignee.as_ref() {
            struct_ser.serialize_field("assignee", v)?;
        }
        if !self.head_sha.is_empty() {
            struct_ser.serialize_field("head_sha", &self.head_sha)?;
        }
        if !self.merge_commit_sha.is_empty() {
            struct_ser.serialize_field("merge_commit_sha", &self.merge_commit_sha)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.merged_at.as_ref() {
            struct_ser.serialize_field("merged_at", v)?;
        }
        if let Some(v) = self.closed_at.as_ref() {
            struct_ser.serialize_field("closed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullRequestInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "number",
            "title",
            "body",
            "source_branch",
            "sourceBranch",
            "target_branch",
            "targetBranch",
            "status",
            "merge_method",
            "mergeMethod",
            "author",
            "merged_by",
            "mergedBy",
            "assignee",
            "head_sha",
            "headSha",
            "merge_commit_sha",
            "mergeCommitSha",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "merged_at",
            "mergedAt",
            "closed_at",
            "closedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Number,
            Title,
            Body,
            SourceBranch,
            TargetBranch,
            Status,
            MergeMethod,
            Author,
            MergedBy,
            Assignee,
            HeadSha,
            MergeCommitSha,
            CreatedAt,
            UpdatedAt,
            MergedAt,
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
                            "number" => Ok(GeneratedField::Number),
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "sourceBranch" | "source_branch" => Ok(GeneratedField::SourceBranch),
                            "targetBranch" | "target_branch" => Ok(GeneratedField::TargetBranch),
                            "status" => Ok(GeneratedField::Status),
                            "mergeMethod" | "merge_method" => Ok(GeneratedField::MergeMethod),
                            "author" => Ok(GeneratedField::Author),
                            "mergedBy" | "merged_by" => Ok(GeneratedField::MergedBy),
                            "assignee" => Ok(GeneratedField::Assignee),
                            "headSha" | "head_sha" => Ok(GeneratedField::HeadSha),
                            "mergeCommitSha" | "merge_commit_sha" => Ok(GeneratedField::MergeCommitSha),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "mergedAt" | "merged_at" => Ok(GeneratedField::MergedAt),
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
            type Value = PullRequestInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PullRequestInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullRequestInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut number__ = None;
                let mut title__ = None;
                let mut body__ = None;
                let mut source_branch__ = None;
                let mut target_branch__ = None;
                let mut status__ = None;
                let mut merge_method__ = None;
                let mut author__ = None;
                let mut merged_by__ = None;
                let mut assignee__ = None;
                let mut head_sha__ = None;
                let mut merge_commit_sha__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut merged_at__ = None;
                let mut closed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourceBranch => {
                            if source_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceBranch"));
                            }
                            source_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetBranch => {
                            if target_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetBranch"));
                            }
                            target_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MergeMethod => {
                            if merge_method__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeMethod"));
                            }
                            merge_method__ = map_.next_value()?;
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::MergedBy => {
                            if merged_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergedBy"));
                            }
                            merged_by__ = map_.next_value()?;
                        }
                        GeneratedField::Assignee => {
                            if assignee__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assignee"));
                            }
                            assignee__ = map_.next_value()?;
                        }
                        GeneratedField::HeadSha => {
                            if head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headSha"));
                            }
                            head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MergeCommitSha => {
                            if merge_commit_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeCommitSha"));
                            }
                            merge_commit_sha__ = Some(map_.next_value()?);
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
                        GeneratedField::MergedAt => {
                            if merged_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergedAt"));
                            }
                            merged_at__ = map_.next_value()?;
                        }
                        GeneratedField::ClosedAt => {
                            if closed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("closedAt"));
                            }
                            closed_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullRequestInfo {
                    number: number__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    source_branch: source_branch__.unwrap_or_default(),
                    target_branch: target_branch__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    merge_method: merge_method__,
                    author: author__,
                    merged_by: merged_by__,
                    assignee: assignee__,
                    head_sha: head_sha__.unwrap_or_default(),
                    merge_commit_sha: merge_commit_sha__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    merged_at: merged_at__,
                    closed_at: closed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PullRequestInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PullRequestReviewEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.pull_request.is_some() {
            len += 1;
        }
        if self.review.is_some() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.PullRequestReviewEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.pull_request.as_ref() {
            struct_ser.serialize_field("pull_request", v)?;
        }
        if let Some(v) = self.review.as_ref() {
            struct_ser.serialize_field("review", v)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PullRequestReviewEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "pull_request",
            "pullRequest",
            "review",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            PullRequest,
            Review,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "pullRequest" | "pull_request" => Ok(GeneratedField::PullRequest),
                            "review" => Ok(GeneratedField::Review),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PullRequestReviewEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.PullRequestReviewEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PullRequestReviewEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut pull_request__ = None;
                let mut review__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::PullRequest => {
                            if pull_request__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pullRequest"));
                            }
                            pull_request__ = map_.next_value()?;
                        }
                        GeneratedField::Review => {
                            if review__.is_some() {
                                return Err(serde::de::Error::duplicate_field("review"));
                            }
                            review__ = map_.next_value()?;
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PullRequestReviewEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    pull_request: pull_request__,
                    review: review__,
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.PullRequestReviewEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RefChanged {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if !self.ref_type.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.before_sha.is_empty() {
            len += 1;
        }
        if !self.after_sha.is_empty() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RefChanged", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if !self.ref_type.is_empty() {
            struct_ser.serialize_field("ref_type", &self.ref_type)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.before_sha.is_empty() {
            struct_ser.serialize_field("before_sha", &self.before_sha)?;
        }
        if !self.after_sha.is_empty() {
            struct_ser.serialize_field("after_sha", &self.after_sha)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RefChanged {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "ref_type",
            "refType",
            "repository",
            "sender",
            "ref",
            "before_sha",
            "beforeSha",
            "after_sha",
            "afterSha",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            RefType,
            Repository,
            Sender,
            Ref,
            BeforeSha,
            AfterSha,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "refType" | "ref_type" => Ok(GeneratedField::RefType),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "ref" => Ok(GeneratedField::Ref),
                            "beforeSha" | "before_sha" => Ok(GeneratedField::BeforeSha),
                            "afterSha" | "after_sha" => Ok(GeneratedField::AfterSha),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RefChanged;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RefChanged")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RefChanged, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut ref_type__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut r#ref__ = None;
                let mut before_sha__ = None;
                let mut after_sha__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RefType => {
                            if ref_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("refType"));
                            }
                            ref_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BeforeSha => {
                            if before_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("beforeSha"));
                            }
                            before_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AfterSha => {
                            if after_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("afterSha"));
                            }
                            after_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RefChanged {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    ref_type: ref_type__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    r#ref: r#ref__.unwrap_or_default(),
                    before_sha: before_sha__.unwrap_or_default(),
                    after_sha: after_sha__.unwrap_or_default(),
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RefChanged", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RenameAppStateSlotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.slot_id.is_empty() {
            len += 1;
        }
        if !self.label.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RenameAppStateSlotRequest", len)?;
        if !self.slot_id.is_empty() {
            struct_ser.serialize_field("slot_id", &self.slot_id)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RenameAppStateSlotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "slot_id",
            "slotId",
            "label",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SlotId,
            Label,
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
                            "slotId" | "slot_id" => Ok(GeneratedField::SlotId),
                            "label" => Ok(GeneratedField::Label),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RenameAppStateSlotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RenameAppStateSlotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RenameAppStateSlotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut slot_id__ = None;
                let mut label__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SlotId => {
                            if slot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slotId"));
                            }
                            slot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RenameAppStateSlotRequest {
                    slot_id: slot_id__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RenameAppStateSlotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RenameAppStateSlotResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.slot.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RenameAppStateSlotResponse", len)?;
        if let Some(v) = self.slot.as_ref() {
            struct_ser.serialize_field("slot", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RenameAppStateSlotResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "slot",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Slot,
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
                            "slot" => Ok(GeneratedField::Slot),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RenameAppStateSlotResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RenameAppStateSlotResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RenameAppStateSlotResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut slot__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Slot => {
                            if slot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slot"));
                            }
                            slot__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RenameAppStateSlotResponse {
                    slot: slot__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RenameAppStateSlotResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RepoPushed {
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
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if !self.r#ref.is_empty() {
            len += 1;
        }
        if !self.before_sha.is_empty() {
            len += 1;
        }
        if !self.after_sha.is_empty() {
            len += 1;
        }
        if !self.commits.is_empty() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RepoPushed", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        if !self.before_sha.is_empty() {
            struct_ser.serialize_field("before_sha", &self.before_sha)?;
        }
        if !self.after_sha.is_empty() {
            struct_ser.serialize_field("after_sha", &self.after_sha)?;
        }
        if !self.commits.is_empty() {
            struct_ser.serialize_field("commits", &self.commits)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RepoPushed {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "repository",
            "sender",
            "ref",
            "before_sha",
            "beforeSha",
            "after_sha",
            "afterSha",
            "commits",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Repository,
            Sender,
            Ref,
            BeforeSha,
            AfterSha,
            Commits,
            ForgeExtra,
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
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "ref" => Ok(GeneratedField::Ref),
                            "beforeSha" | "before_sha" => Ok(GeneratedField::BeforeSha),
                            "afterSha" | "after_sha" => Ok(GeneratedField::AfterSha),
                            "commits" => Ok(GeneratedField::Commits),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RepoPushed;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RepoPushed")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RepoPushed, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut r#ref__ = None;
                let mut before_sha__ = None;
                let mut after_sha__ = None;
                let mut commits__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::Ref => {
                            if r#ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ref"));
                            }
                            r#ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BeforeSha => {
                            if before_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("beforeSha"));
                            }
                            before_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AfterSha => {
                            if after_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("afterSha"));
                            }
                            after_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Commits => {
                            if commits__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commits"));
                            }
                            commits__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RepoPushed {
                    meta: meta__,
                    repository: repository__,
                    sender: sender__,
                    r#ref: r#ref__.unwrap_or_default(),
                    before_sha: before_sha__.unwrap_or_default(),
                    after_sha: after_sha__.unwrap_or_default(),
                    commits: commits__.unwrap_or_default(),
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RepoPushed", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RepositoryEvent {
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
        if !self.action.is_empty() {
            len += 1;
        }
        if self.repository.is_some() {
            len += 1;
        }
        if self.sender.is_some() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RepositoryEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if let Some(v) = self.repository.as_ref() {
            struct_ser.serialize_field("repository", v)?;
        }
        if let Some(v) = self.sender.as_ref() {
            struct_ser.serialize_field("sender", v)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RepositoryEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "action",
            "repository",
            "sender",
            "forge_extra",
            "forgeExtra",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Action,
            Repository,
            Sender,
            ForgeExtra,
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
                            "action" => Ok(GeneratedField::Action),
                            "repository" => Ok(GeneratedField::Repository),
                            "sender" => Ok(GeneratedField::Sender),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RepositoryEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RepositoryEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RepositoryEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut action__ = None;
                let mut repository__ = None;
                let mut sender__ = None;
                let mut forge_extra__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repository => {
                            if repository__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repository"));
                            }
                            repository__ = map_.next_value()?;
                        }
                        GeneratedField::Sender => {
                            if sender__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sender"));
                            }
                            sender__ = map_.next_value()?;
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RepositoryEvent {
                    meta: meta__,
                    action: action__.unwrap_or_default(),
                    repository: repository__,
                    sender: sender__,
                    forge_extra: forge_extra__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RepositoryEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RepositoryInfo {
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
        if !self.project_name.is_empty() {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.default_branch.is_empty() {
            len += 1;
        }
        if self.private {
            len += 1;
        }
        if self.owner.is_some() {
            len += 1;
        }
        if !self.http_url.is_empty() {
            len += 1;
        }
        if !self.ssh_url.is_empty() {
            len += 1;
        }
        if !self.upstream.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.RepositoryInfo", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.project_name.is_empty() {
            struct_ser.serialize_field("project_name", &self.project_name)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.default_branch.is_empty() {
            struct_ser.serialize_field("default_branch", &self.default_branch)?;
        }
        if self.private {
            struct_ser.serialize_field("private", &self.private)?;
        }
        if let Some(v) = self.owner.as_ref() {
            struct_ser.serialize_field("owner", v)?;
        }
        if !self.http_url.is_empty() {
            struct_ser.serialize_field("http_url", &self.http_url)?;
        }
        if !self.ssh_url.is_empty() {
            struct_ser.serialize_field("ssh_url", &self.ssh_url)?;
        }
        if !self.upstream.is_empty() {
            struct_ser.serialize_field("upstream", &self.upstream)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RepositoryInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "project_name",
            "projectName",
            "description",
            "default_branch",
            "defaultBranch",
            "private",
            "owner",
            "http_url",
            "httpUrl",
            "ssh_url",
            "sshUrl",
            "upstream",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            ProjectName,
            Description,
            DefaultBranch,
            Private,
            Owner,
            HttpUrl,
            SshUrl,
            Upstream,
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
                            "projectName" | "project_name" => Ok(GeneratedField::ProjectName),
                            "description" => Ok(GeneratedField::Description),
                            "defaultBranch" | "default_branch" => Ok(GeneratedField::DefaultBranch),
                            "private" => Ok(GeneratedField::Private),
                            "owner" => Ok(GeneratedField::Owner),
                            "httpUrl" | "http_url" => Ok(GeneratedField::HttpUrl),
                            "sshUrl" | "ssh_url" => Ok(GeneratedField::SshUrl),
                            "upstream" => Ok(GeneratedField::Upstream),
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
            type Value = RepositoryInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.RepositoryInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RepositoryInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut project_name__ = None;
                let mut description__ = None;
                let mut default_branch__ = None;
                let mut private__ = None;
                let mut owner__ = None;
                let mut http_url__ = None;
                let mut ssh_url__ = None;
                let mut upstream__ = None;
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
                        GeneratedField::ProjectName => {
                            if project_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectName"));
                            }
                            project_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DefaultBranch => {
                            if default_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("defaultBranch"));
                            }
                            default_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Private => {
                            if private__.is_some() {
                                return Err(serde::de::Error::duplicate_field("private"));
                            }
                            private__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = map_.next_value()?;
                        }
                        GeneratedField::HttpUrl => {
                            if http_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("httpUrl"));
                            }
                            http_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SshUrl => {
                            if ssh_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sshUrl"));
                            }
                            ssh_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Upstream => {
                            if upstream__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstream"));
                            }
                            upstream__ = Some(map_.next_value()?);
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RepositoryInfo {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    project_name: project_name__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    default_branch: default_branch__.unwrap_or_default(),
                    private: private__.unwrap_or_default(),
                    owner: owner__,
                    http_url: http_url__.unwrap_or_default(),
                    ssh_url: ssh_url__.unwrap_or_default(),
                    upstream: upstream__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.RepositoryInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReviewInfo {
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
        if self.author.is_some() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if self.comments_count != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ReviewInfo", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if let Some(v) = self.author.as_ref() {
            struct_ser.serialize_field("author", v)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if self.comments_count != 0 {
            struct_ser.serialize_field("comments_count", &self.comments_count)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReviewInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "author",
            "state",
            "body",
            "comments_count",
            "commentsCount",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Author,
            State,
            Body,
            CommentsCount,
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
                            "author" => Ok(GeneratedField::Author),
                            "state" => Ok(GeneratedField::State),
                            "body" => Ok(GeneratedField::Body),
                            "commentsCount" | "comments_count" => Ok(GeneratedField::CommentsCount),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReviewInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ReviewInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReviewInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut author__ = None;
                let mut state__ = None;
                let mut body__ = None;
                let mut comments_count__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = map_.next_value()?;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CommentsCount => {
                            if comments_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commentsCount"));
                            }
                            comments_count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReviewInfo {
                    id: id__.unwrap_or_default(),
                    author: author__,
                    state: state__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    comments_count: comments_count__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ReviewInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReviewUpstreamPullRequestRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.event.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.head_sha.is_empty() {
            len += 1;
        }
        if !self.on_behalf_of.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ReviewUpstreamPullRequestRequest", len)?;
        if !self.event.is_empty() {
            struct_ser.serialize_field("event", &self.event)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.head_sha.is_empty() {
            struct_ser.serialize_field("head_sha", &self.head_sha)?;
        }
        if !self.on_behalf_of.is_empty() {
            struct_ser.serialize_field("on_behalf_of", &self.on_behalf_of)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReviewUpstreamPullRequestRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "event",
            "body",
            "head_sha",
            "headSha",
            "on_behalf_of",
            "onBehalfOf",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Event,
            Body,
            HeadSha,
            OnBehalfOf,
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
                            "event" => Ok(GeneratedField::Event),
                            "body" => Ok(GeneratedField::Body),
                            "headSha" | "head_sha" => Ok(GeneratedField::HeadSha),
                            "onBehalfOf" | "on_behalf_of" => Ok(GeneratedField::OnBehalfOf),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReviewUpstreamPullRequestRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ReviewUpstreamPullRequestRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReviewUpstreamPullRequestRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut event__ = None;
                let mut body__ = None;
                let mut head_sha__ = None;
                let mut on_behalf_of__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Event => {
                            if event__.is_some() {
                                return Err(serde::de::Error::duplicate_field("event"));
                            }
                            event__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeadSha => {
                            if head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headSha"));
                            }
                            head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OnBehalfOf => {
                            if on_behalf_of__.is_some() {
                                return Err(serde::de::Error::duplicate_field("onBehalfOf"));
                            }
                            on_behalf_of__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReviewUpstreamPullRequestRequest {
                    event: event__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    head_sha: head_sha__.unwrap_or_default(),
                    on_behalf_of: on_behalf_of__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ReviewUpstreamPullRequestRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReviewUpstreamPullRequestResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.id != 0 {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.head_sha.is_empty() {
            len += 1;
        }
        if self.submitted_at.is_some() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ReviewUpstreamPullRequestResponse", len)?;
        if self.id != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("id", ToString::to_string(&self.id).as_str())?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.head_sha.is_empty() {
            struct_ser.serialize_field("head_sha", &self.head_sha)?;
        }
        if let Some(v) = self.submitted_at.as_ref() {
            struct_ser.serialize_field("submitted_at", v)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReviewUpstreamPullRequestResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "state",
            "body",
            "head_sha",
            "headSha",
            "submitted_at",
            "submittedAt",
            "url",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            State,
            Body,
            HeadSha,
            SubmittedAt,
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
                            "id" => Ok(GeneratedField::Id),
                            "state" => Ok(GeneratedField::State),
                            "body" => Ok(GeneratedField::Body),
                            "headSha" | "head_sha" => Ok(GeneratedField::HeadSha),
                            "submittedAt" | "submitted_at" => Ok(GeneratedField::SubmittedAt),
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
            type Value = ReviewUpstreamPullRequestResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ReviewUpstreamPullRequestResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReviewUpstreamPullRequestResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut state__ = None;
                let mut body__ = None;
                let mut head_sha__ = None;
                let mut submitted_at__ = None;
                let mut url__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeadSha => {
                            if head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headSha"));
                            }
                            head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SubmittedAt => {
                            if submitted_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("submittedAt"));
                            }
                            submitted_at__ = map_.next_value()?;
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
                Ok(ReviewUpstreamPullRequestResponse {
                    id: id__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    head_sha: head_sha__.unwrap_or_default(),
                    submitted_at: submitted_at__,
                    url: url__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ReviewUpstreamPullRequestResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetWebBundleVisibilityRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.game_id.is_empty() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.visibility.is_empty() {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.SetWebBundleVisibilityRequest", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.game_id.is_empty() {
            struct_ser.serialize_field("game_id", &self.game_id)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.visibility.is_empty() {
            struct_ser.serialize_field("visibility", &self.visibility)?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetWebBundleVisibilityRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "game_id",
            "gameId",
            "channel",
            "visibility",
            "app_id",
            "appId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            GameId,
            Channel,
            Visibility,
            AppId,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "gameId" | "game_id" => Ok(GeneratedField::GameId),
                            "channel" => Ok(GeneratedField::Channel),
                            "visibility" => Ok(GeneratedField::Visibility),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetWebBundleVisibilityRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.SetWebBundleVisibilityRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetWebBundleVisibilityRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut game_id__ = None;
                let mut channel__ = None;
                let mut visibility__ = None;
                let mut app_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Visibility => {
                            if visibility__.is_some() {
                                return Err(serde::de::Error::duplicate_field("visibility"));
                            }
                            visibility__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetWebBundleVisibilityRequest {
                    project_id: project_id__.unwrap_or_default(),
                    game_id: game_id__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    visibility: visibility__.unwrap_or_default(),
                    app_id: app_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.SetWebBundleVisibilityRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetWebBundleVisibilityResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.visibility.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.SetWebBundleVisibilityResponse", len)?;
        if let Some(v) = self.visibility.as_ref() {
            struct_ser.serialize_field("visibility", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetWebBundleVisibilityResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "visibility",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Visibility,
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
                            "visibility" => Ok(GeneratedField::Visibility),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetWebBundleVisibilityResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.SetWebBundleVisibilityResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetWebBundleVisibilityResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut visibility__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Visibility => {
                            if visibility__.is_some() {
                                return Err(serde::de::Error::duplicate_field("visibility"));
                            }
                            visibility__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetWebBundleVisibilityResponse {
                    visibility: visibility__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.SetWebBundleVisibilityResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Setting {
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
        if self.value.is_some() {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        if self.default.is_some() {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if self.value_type != 0 {
            len += 1;
        }
        if !self.allowed_values.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.Setting", len)?;
        if !self.key.is_empty() {
            struct_ser.serialize_field("key", &self.key)?;
        }
        if let Some(v) = self.value.as_ref() {
            struct_ser.serialize_field("value", v)?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if let Some(v) = self.default.as_ref() {
            struct_ser.serialize_field("default", v)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if self.value_type != 0 {
            let v = SettingValueType::try_from(self.value_type)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.value_type)))?;
            struct_ser.serialize_field("value_type", &v)?;
        }
        if !self.allowed_values.is_empty() {
            struct_ser.serialize_field("allowed_values", &self.allowed_values)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Setting {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "key",
            "value",
            "source",
            "default",
            "description",
            "error",
            "value_type",
            "valueType",
            "allowed_values",
            "allowedValues",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Key,
            Value,
            Source,
            Default,
            Description,
            Error,
            ValueType,
            AllowedValues,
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
                            "source" => Ok(GeneratedField::Source),
                            "default" => Ok(GeneratedField::Default),
                            "description" => Ok(GeneratedField::Description),
                            "error" => Ok(GeneratedField::Error),
                            "valueType" | "value_type" => Ok(GeneratedField::ValueType),
                            "allowedValues" | "allowed_values" => Ok(GeneratedField::AllowedValues),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Setting;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.Setting")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Setting, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut key__ = None;
                let mut value__ = None;
                let mut source__ = None;
                let mut default__ = None;
                let mut description__ = None;
                let mut error__ = None;
                let mut value_type__ = None;
                let mut allowed_values__ = None;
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
                            value__ = map_.next_value()?;
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Default => {
                            if default__.is_some() {
                                return Err(serde::de::Error::duplicate_field("default"));
                            }
                            default__ = map_.next_value()?;
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ValueType => {
                            if value_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("valueType"));
                            }
                            value_type__ = Some(map_.next_value::<SettingValueType>()? as i32);
                        }
                        GeneratedField::AllowedValues => {
                            if allowed_values__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowedValues"));
                            }
                            allowed_values__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Setting {
                    key: key__.unwrap_or_default(),
                    value: value__,
                    source: source__.unwrap_or_default(),
                    default: default__,
                    description: description__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    value_type: value_type__.unwrap_or_default(),
                    allowed_values: allowed_values__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.Setting", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SettingChange {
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
        if !self.key.is_empty() {
            len += 1;
        }
        if !self.old_value.is_empty() {
            len += 1;
        }
        if !self.new_value.is_empty() {
            len += 1;
        }
        if !self.actor_id.is_empty() {
            len += 1;
        }
        if !self.actor_name.is_empty() {
            len += 1;
        }
        if !self.auth_method.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.SettingChange", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.key.is_empty() {
            struct_ser.serialize_field("key", &self.key)?;
        }
        if !self.old_value.is_empty() {
            struct_ser.serialize_field("old_value", &self.old_value)?;
        }
        if !self.new_value.is_empty() {
            struct_ser.serialize_field("new_value", &self.new_value)?;
        }
        if !self.actor_id.is_empty() {
            struct_ser.serialize_field("actor_id", &self.actor_id)?;
        }
        if !self.actor_name.is_empty() {
            struct_ser.serialize_field("actor_name", &self.actor_name)?;
        }
        if !self.auth_method.is_empty() {
            struct_ser.serialize_field("auth_method", &self.auth_method)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SettingChange {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "key",
            "old_value",
            "oldValue",
            "new_value",
            "newValue",
            "actor_id",
            "actorId",
            "actor_name",
            "actorName",
            "auth_method",
            "authMethod",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Key,
            OldValue,
            NewValue,
            ActorId,
            ActorName,
            AuthMethod,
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
                            "key" => Ok(GeneratedField::Key),
                            "oldValue" | "old_value" => Ok(GeneratedField::OldValue),
                            "newValue" | "new_value" => Ok(GeneratedField::NewValue),
                            "actorId" | "actor_id" => Ok(GeneratedField::ActorId),
                            "actorName" | "actor_name" => Ok(GeneratedField::ActorName),
                            "authMethod" | "auth_method" => Ok(GeneratedField::AuthMethod),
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
            type Value = SettingChange;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.SettingChange")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SettingChange, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut key__ = None;
                let mut old_value__ = None;
                let mut new_value__ = None;
                let mut actor_id__ = None;
                let mut actor_name__ = None;
                let mut auth_method__ = None;
                let mut created_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Key => {
                            if key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("key"));
                            }
                            key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OldValue => {
                            if old_value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("oldValue"));
                            }
                            old_value__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NewValue => {
                            if new_value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("newValue"));
                            }
                            new_value__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ActorId => {
                            if actor_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actorId"));
                            }
                            actor_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ActorName => {
                            if actor_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actorName"));
                            }
                            actor_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AuthMethod => {
                            if auth_method__.is_some() {
                                return Err(serde::de::Error::duplicate_field("authMethod"));
                            }
                            auth_method__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SettingChange {
                    id: id__.unwrap_or_default(),
                    key: key__.unwrap_or_default(),
                    old_value: old_value__.unwrap_or_default(),
                    new_value: new_value__.unwrap_or_default(),
                    actor_id: actor_id__.unwrap_or_default(),
                    actor_name: actor_name__.unwrap_or_default(),
                    auth_method: auth_method__.unwrap_or_default(),
                    created_at: created_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.SettingChange", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SettingValueType {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "SETTING_VALUE_TYPE_UNSPECIFIED",
            Self::Text => "SETTING_VALUE_TYPE_TEXT",
            Self::Integer => "SETTING_VALUE_TYPE_INTEGER",
            Self::Duration => "SETTING_VALUE_TYPE_DURATION",
            Self::Schedule => "SETTING_VALUE_TYPE_SCHEDULE",
            Self::Size => "SETTING_VALUE_TYPE_SIZE",
            Self::Choice => "SETTING_VALUE_TYPE_CHOICE",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for SettingValueType {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "SETTING_VALUE_TYPE_UNSPECIFIED",
            "SETTING_VALUE_TYPE_TEXT",
            "SETTING_VALUE_TYPE_INTEGER",
            "SETTING_VALUE_TYPE_DURATION",
            "SETTING_VALUE_TYPE_SCHEDULE",
            "SETTING_VALUE_TYPE_SIZE",
            "SETTING_VALUE_TYPE_CHOICE",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SettingValueType;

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
                    "SETTING_VALUE_TYPE_UNSPECIFIED" => Ok(SettingValueType::Unspecified),
                    "SETTING_VALUE_TYPE_TEXT" => Ok(SettingValueType::Text),
                    "SETTING_VALUE_TYPE_INTEGER" => Ok(SettingValueType::Integer),
                    "SETTING_VALUE_TYPE_DURATION" => Ok(SettingValueType::Duration),
                    "SETTING_VALUE_TYPE_SCHEDULE" => Ok(SettingValueType::Schedule),
                    "SETTING_VALUE_TYPE_SIZE" => Ok(SettingValueType::Size),
                    "SETTING_VALUE_TYPE_CHOICE" => Ok(SettingValueType::Choice),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ShareAppStateSnapshotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.snapshot_id.is_empty() {
            len += 1;
        }
        if !self.recipient_user_ids.is_empty() {
            len += 1;
        }
        if self.destination.is_some() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ShareAppStateSnapshotRequest", len)?;
        if !self.snapshot_id.is_empty() {
            struct_ser.serialize_field("snapshot_id", &self.snapshot_id)?;
        }
        if !self.recipient_user_ids.is_empty() {
            struct_ser.serialize_field("recipient_user_ids", &self.recipient_user_ids)?;
        }
        if let Some(v) = self.destination.as_ref() {
            struct_ser.serialize_field("destination", v)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ShareAppStateSnapshotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshot_id",
            "snapshotId",
            "recipient_user_ids",
            "recipientUserIds",
            "destination",
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SnapshotId,
            RecipientUserIds,
            Destination,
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
                            "snapshotId" | "snapshot_id" => Ok(GeneratedField::SnapshotId),
                            "recipientUserIds" | "recipient_user_ids" => Ok(GeneratedField::RecipientUserIds),
                            "destination" => Ok(GeneratedField::Destination),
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
            type Value = ShareAppStateSnapshotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ShareAppStateSnapshotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ShareAppStateSnapshotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshot_id__ = None;
                let mut recipient_user_ids__ = None;
                let mut destination__ = None;
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SnapshotId => {
                            if snapshot_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotId"));
                            }
                            snapshot_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RecipientUserIds => {
                            if recipient_user_ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("recipientUserIds"));
                            }
                            recipient_user_ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Destination => {
                            if destination__.is_some() {
                                return Err(serde::de::Error::duplicate_field("destination"));
                            }
                            destination__ = map_.next_value()?;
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
                Ok(ShareAppStateSnapshotRequest {
                    snapshot_id: snapshot_id__.unwrap_or_default(),
                    recipient_user_ids: recipient_user_ids__.unwrap_or_default(),
                    destination: destination__,
                    expires_at: expires_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ShareAppStateSnapshotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ShareAppStateSnapshotResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.invitations.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.ShareAppStateSnapshotResponse", len)?;
        if !self.invitations.is_empty() {
            struct_ser.serialize_field("invitations", &self.invitations)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ShareAppStateSnapshotResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "invitations",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Invitations,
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
                            "invitations" => Ok(GeneratedField::Invitations),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ShareAppStateSnapshotResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.ShareAppStateSnapshotResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ShareAppStateSnapshotResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut invitations__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Invitations => {
                            if invitations__.is_some() {
                                return Err(serde::de::Error::duplicate_field("invitations"));
                            }
                            invitations__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ShareAppStateSnapshotResponse {
                    invitations: invitations__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.ShareAppStateSnapshotResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateIssueRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.title.is_some() {
            len += 1;
        }
        if self.body.is_some() {
            len += 1;
        }
        if self.status.is_some() {
            len += 1;
        }
        if self.resolution.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.assignee_id.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UpdateIssueRequest", len)?;
        if let Some(v) = self.title.as_ref() {
            struct_ser.serialize_field("title", v)?;
        }
        if let Some(v) = self.body.as_ref() {
            struct_ser.serialize_field("body", v)?;
        }
        if let Some(v) = self.status.as_ref() {
            struct_ser.serialize_field("status", v)?;
        }
        if let Some(v) = self.resolution.as_ref() {
            struct_ser.serialize_field("resolution", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.assignee_id.as_ref() {
            struct_ser.serialize_field("assignee_id", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateIssueRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "title",
            "body",
            "status",
            "resolution",
            "labels",
            "assignee_id",
            "assigneeId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Title,
            Body,
            Status,
            Resolution,
            Labels,
            AssigneeId,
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
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "status" => Ok(GeneratedField::Status),
                            "resolution" => Ok(GeneratedField::Resolution),
                            "labels" => Ok(GeneratedField::Labels),
                            "assigneeId" | "assignee_id" => Ok(GeneratedField::AssigneeId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateIssueRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UpdateIssueRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateIssueRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut title__ = None;
                let mut body__ = None;
                let mut status__ = None;
                let mut resolution__ = None;
                let mut labels__ = None;
                let mut assignee_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = map_.next_value()?;
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = map_.next_value()?;
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = map_.next_value()?;
                        }
                        GeneratedField::Resolution => {
                            if resolution__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resolution"));
                            }
                            resolution__ = map_.next_value()?;
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AssigneeId => {
                            if assignee_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assigneeId"));
                            }
                            assignee_id__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateIssueRequest {
                    title: title__,
                    body: body__,
                    status: status__,
                    resolution: resolution__,
                    labels: labels__.unwrap_or_default(),
                    assignee_id: assignee_id__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UpdateIssueRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdatePullRequestRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.title.is_some() {
            len += 1;
        }
        if self.body.is_some() {
            len += 1;
        }
        if self.status.is_some() {
            len += 1;
        }
        if self.assignee_id.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UpdatePullRequestRequest", len)?;
        if let Some(v) = self.title.as_ref() {
            struct_ser.serialize_field("title", v)?;
        }
        if let Some(v) = self.body.as_ref() {
            struct_ser.serialize_field("body", v)?;
        }
        if let Some(v) = self.status.as_ref() {
            struct_ser.serialize_field("status", v)?;
        }
        if let Some(v) = self.assignee_id.as_ref() {
            struct_ser.serialize_field("assignee_id", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdatePullRequestRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "title",
            "body",
            "status",
            "assignee_id",
            "assigneeId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Title,
            Body,
            Status,
            AssigneeId,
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
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "status" => Ok(GeneratedField::Status),
                            "assigneeId" | "assignee_id" => Ok(GeneratedField::AssigneeId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdatePullRequestRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UpdatePullRequestRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdatePullRequestRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut title__ = None;
                let mut body__ = None;
                let mut status__ = None;
                let mut assignee_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = map_.next_value()?;
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = map_.next_value()?;
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = map_.next_value()?;
                        }
                        GeneratedField::AssigneeId => {
                            if assignee_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assigneeId"));
                            }
                            assignee_id__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdatePullRequestRequest {
                    title: title__,
                    body: body__,
                    status: status__,
                    assignee_id: assignee_id__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UpdatePullRequestRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateSettingRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.value.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UpdateSettingRequest", len)?;
        if let Some(v) = self.value.as_ref() {
            struct_ser.serialize_field("value", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateSettingRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "value",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Value,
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
                            "value" => Ok(GeneratedField::Value),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateSettingRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UpdateSettingRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateSettingRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut value__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Value => {
                            if value__.is_some() {
                                return Err(serde::de::Error::duplicate_field("value"));
                            }
                            value__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateSettingRequest {
                    value: value__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UpdateSettingRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UploadAppStateFileRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.grant.is_some() {
            len += 1;
        }
        if !self.write_id.is_empty() {
            len += 1;
        }
        if !self.sha256.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UploadAppStateFileRequest", len)?;
        if let Some(v) = self.grant.as_ref() {
            struct_ser.serialize_field("grant", v)?;
        }
        if !self.write_id.is_empty() {
            struct_ser.serialize_field("write_id", &self.write_id)?;
        }
        if !self.sha256.is_empty() {
            struct_ser.serialize_field("sha256", &self.sha256)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UploadAppStateFileRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "grant",
            "write_id",
            "writeId",
            "sha256",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Grant,
            WriteId,
            Sha256,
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
                            "grant" => Ok(GeneratedField::Grant),
                            "writeId" | "write_id" => Ok(GeneratedField::WriteId),
                            "sha256" => Ok(GeneratedField::Sha256),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UploadAppStateFileRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UploadAppStateFileRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UploadAppStateFileRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut grant__ = None;
                let mut write_id__ = None;
                let mut sha256__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Grant => {
                            if grant__.is_some() {
                                return Err(serde::de::Error::duplicate_field("grant"));
                            }
                            grant__ = map_.next_value()?;
                        }
                        GeneratedField::WriteId => {
                            if write_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("writeId"));
                            }
                            write_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sha256 => {
                            if sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha256"));
                            }
                            sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UploadAppStateFileRequest {
                    grant: grant__,
                    write_id: write_id__.unwrap_or_default(),
                    sha256: sha256__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UploadAppStateFileRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UploadAppStateFileResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.sha256.is_empty() {
            len += 1;
        }
        if self.size != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UploadAppStateFileResponse", len)?;
        if !self.sha256.is_empty() {
            struct_ser.serialize_field("sha256", &self.sha256)?;
        }
        if self.size != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size", ToString::to_string(&self.size).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UploadAppStateFileResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sha256",
            "size",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Sha256,
            Size,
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
                            "sha256" => Ok(GeneratedField::Sha256),
                            "size" => Ok(GeneratedField::Size),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UploadAppStateFileResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UploadAppStateFileResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UploadAppStateFileResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut sha256__ = None;
                let mut size__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Sha256 => {
                            if sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha256"));
                            }
                            sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Size => {
                            if size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("size"));
                            }
                            size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UploadAppStateFileResponse {
                    sha256: sha256__.unwrap_or_default(),
                    size: size__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UploadAppStateFileResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UploadOwner {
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
        if !self.id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UploadOwner", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UploadOwner {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "id",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Id,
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
                            "id" => Ok(GeneratedField::Id),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UploadOwner;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UploadOwner")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UploadOwner, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UploadOwner {
                    kind: kind__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UploadOwner", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UploadWebBundleFileRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.upload_id.is_empty() {
            len += 1;
        }
        if !self.sha256.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UploadWebBundleFileRequest", len)?;
        if !self.upload_id.is_empty() {
            struct_ser.serialize_field("upload_id", &self.upload_id)?;
        }
        if !self.sha256.is_empty() {
            struct_ser.serialize_field("sha256", &self.sha256)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UploadWebBundleFileRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "upload_id",
            "uploadId",
            "sha256",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            UploadId,
            Sha256,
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
                            "uploadId" | "upload_id" => Ok(GeneratedField::UploadId),
                            "sha256" => Ok(GeneratedField::Sha256),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UploadWebBundleFileRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UploadWebBundleFileRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UploadWebBundleFileRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut upload_id__ = None;
                let mut sha256__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::UploadId => {
                            if upload_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uploadId"));
                            }
                            upload_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sha256 => {
                            if sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha256"));
                            }
                            sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UploadWebBundleFileRequest {
                    upload_id: upload_id__.unwrap_or_default(),
                    sha256: sha256__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UploadWebBundleFileRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UploadWebBundleFileResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.sha256.is_empty() {
            len += 1;
        }
        if self.size != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UploadWebBundleFileResponse", len)?;
        if !self.sha256.is_empty() {
            struct_ser.serialize_field("sha256", &self.sha256)?;
        }
        if self.size != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size", ToString::to_string(&self.size).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UploadWebBundleFileResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sha256",
            "size",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Sha256,
            Size,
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
                            "sha256" => Ok(GeneratedField::Sha256),
                            "size" => Ok(GeneratedField::Size),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UploadWebBundleFileResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UploadWebBundleFileResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UploadWebBundleFileResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut sha256__ = None;
                let mut size__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Sha256 => {
                            if sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha256"));
                            }
                            sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Size => {
                            if size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("size"));
                            }
                            size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UploadWebBundleFileResponse {
                    sha256: sha256__.unwrap_or_default(),
                    size: size__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UploadWebBundleFileResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpstreamEvent {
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
        if !self.id.is_empty() {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        if !self.repo.is_empty() {
            len += 1;
        }
        if !self.upstream_repo.is_empty() {
            len += 1;
        }
        if !self.r#type.is_empty() {
            len += 1;
        }
        if !self.action.is_empty() {
            len += 1;
        }
        if !self.result.is_empty() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if self.recorded_at.is_some() {
            len += 1;
        }
        if self.backfill {
            len += 1;
        }
        if !self.actor.is_empty() {
            len += 1;
        }
        if !self.author_association.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.commit_sha.is_empty() {
            len += 1;
        }
        if !self.branch.is_empty() {
            len += 1;
        }
        if !self.head_repo.is_empty() {
            len += 1;
        }
        if self.number != 0 {
            len += 1;
        }
        if !self.run_id.is_empty() {
            len += 1;
        }
        if self.run_attempt != 0 {
            len += 1;
        }
        if !self.tag.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.forge_extra.is_some() {
            len += 1;
        }
        if !self.target_branch.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UpstreamEvent", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if !self.repo.is_empty() {
            struct_ser.serialize_field("repo", &self.repo)?;
        }
        if !self.upstream_repo.is_empty() {
            struct_ser.serialize_field("upstream_repo", &self.upstream_repo)?;
        }
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if !self.result.is_empty() {
            struct_ser.serialize_field("result", &self.result)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if let Some(v) = self.recorded_at.as_ref() {
            struct_ser.serialize_field("recorded_at", v)?;
        }
        if self.backfill {
            struct_ser.serialize_field("backfill", &self.backfill)?;
        }
        if !self.actor.is_empty() {
            struct_ser.serialize_field("actor", &self.actor)?;
        }
        if !self.author_association.is_empty() {
            struct_ser.serialize_field("author_association", &self.author_association)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.commit_sha.is_empty() {
            struct_ser.serialize_field("commit_sha", &self.commit_sha)?;
        }
        if !self.branch.is_empty() {
            struct_ser.serialize_field("branch", &self.branch)?;
        }
        if !self.head_repo.is_empty() {
            struct_ser.serialize_field("head_repo", &self.head_repo)?;
        }
        if self.number != 0 {
            struct_ser.serialize_field("number", &self.number)?;
        }
        if !self.run_id.is_empty() {
            struct_ser.serialize_field("run_id", &self.run_id)?;
        }
        if self.run_attempt != 0 {
            struct_ser.serialize_field("run_attempt", &self.run_attempt)?;
        }
        if !self.tag.is_empty() {
            struct_ser.serialize_field("tag", &self.tag)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.forge_extra.as_ref() {
            struct_ser.serialize_field("forge_extra", v)?;
        }
        if !self.target_branch.is_empty() {
            struct_ser.serialize_field("target_branch", &self.target_branch)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpstreamEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "id",
            "seq",
            "source",
            "repo",
            "upstream_repo",
            "upstreamRepo",
            "type",
            "action",
            "result",
            "occurred_at",
            "occurredAt",
            "recorded_at",
            "recordedAt",
            "backfill",
            "actor",
            "author_association",
            "authorAssociation",
            "url",
            "title",
            "commit_sha",
            "commitSha",
            "branch",
            "head_repo",
            "headRepo",
            "number",
            "run_id",
            "runId",
            "run_attempt",
            "runAttempt",
            "tag",
            "labels",
            "forge_extra",
            "forgeExtra",
            "target_branch",
            "targetBranch",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Id,
            Seq,
            Source,
            Repo,
            UpstreamRepo,
            Type,
            Action,
            Result,
            OccurredAt,
            RecordedAt,
            Backfill,
            Actor,
            AuthorAssociation,
            Url,
            Title,
            CommitSha,
            Branch,
            HeadRepo,
            Number,
            RunId,
            RunAttempt,
            Tag,
            Labels,
            ForgeExtra,
            TargetBranch,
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
                            "id" => Ok(GeneratedField::Id),
                            "seq" => Ok(GeneratedField::Seq),
                            "source" => Ok(GeneratedField::Source),
                            "repo" => Ok(GeneratedField::Repo),
                            "upstreamRepo" | "upstream_repo" => Ok(GeneratedField::UpstreamRepo),
                            "type" => Ok(GeneratedField::Type),
                            "action" => Ok(GeneratedField::Action),
                            "result" => Ok(GeneratedField::Result),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
                            "recordedAt" | "recorded_at" => Ok(GeneratedField::RecordedAt),
                            "backfill" => Ok(GeneratedField::Backfill),
                            "actor" => Ok(GeneratedField::Actor),
                            "authorAssociation" | "author_association" => Ok(GeneratedField::AuthorAssociation),
                            "url" => Ok(GeneratedField::Url),
                            "title" => Ok(GeneratedField::Title),
                            "commitSha" | "commit_sha" => Ok(GeneratedField::CommitSha),
                            "branch" => Ok(GeneratedField::Branch),
                            "headRepo" | "head_repo" => Ok(GeneratedField::HeadRepo),
                            "number" => Ok(GeneratedField::Number),
                            "runId" | "run_id" => Ok(GeneratedField::RunId),
                            "runAttempt" | "run_attempt" => Ok(GeneratedField::RunAttempt),
                            "tag" => Ok(GeneratedField::Tag),
                            "labels" => Ok(GeneratedField::Labels),
                            "forgeExtra" | "forge_extra" => Ok(GeneratedField::ForgeExtra),
                            "targetBranch" | "target_branch" => Ok(GeneratedField::TargetBranch),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpstreamEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UpstreamEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpstreamEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut id__ = None;
                let mut seq__ = None;
                let mut source__ = None;
                let mut repo__ = None;
                let mut upstream_repo__ = None;
                let mut r#type__ = None;
                let mut action__ = None;
                let mut result__ = None;
                let mut occurred_at__ = None;
                let mut recorded_at__ = None;
                let mut backfill__ = None;
                let mut actor__ = None;
                let mut author_association__ = None;
                let mut url__ = None;
                let mut title__ = None;
                let mut commit_sha__ = None;
                let mut branch__ = None;
                let mut head_repo__ = None;
                let mut number__ = None;
                let mut run_id__ = None;
                let mut run_attempt__ = None;
                let mut tag__ = None;
                let mut labels__ = None;
                let mut forge_extra__ = None;
                let mut target_branch__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Repo => {
                            if repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repo"));
                            }
                            repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpstreamRepo => {
                            if upstream_repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstreamRepo"));
                            }
                            upstream_repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Result => {
                            if result__.is_some() {
                                return Err(serde::de::Error::duplicate_field("result"));
                            }
                            result__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
                        }
                        GeneratedField::RecordedAt => {
                            if recorded_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("recordedAt"));
                            }
                            recorded_at__ = map_.next_value()?;
                        }
                        GeneratedField::Backfill => {
                            if backfill__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backfill"));
                            }
                            backfill__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AuthorAssociation => {
                            if author_association__.is_some() {
                                return Err(serde::de::Error::duplicate_field("authorAssociation"));
                            }
                            author_association__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CommitSha => {
                            if commit_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commitSha"));
                            }
                            commit_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Branch => {
                            if branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("branch"));
                            }
                            branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeadRepo => {
                            if head_repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headRepo"));
                            }
                            head_repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RunId => {
                            if run_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runId"));
                            }
                            run_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RunAttempt => {
                            if run_attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runAttempt"));
                            }
                            run_attempt__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Tag => {
                            if tag__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tag"));
                            }
                            tag__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Labels => {
                            if labels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("labels"));
                            }
                            labels__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::ForgeExtra => {
                            if forge_extra__.is_some() {
                                return Err(serde::de::Error::duplicate_field("forgeExtra"));
                            }
                            forge_extra__ = map_.next_value()?;
                        }
                        GeneratedField::TargetBranch => {
                            if target_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetBranch"));
                            }
                            target_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpstreamEvent {
                    meta: meta__,
                    id: id__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                    repo: repo__.unwrap_or_default(),
                    upstream_repo: upstream_repo__.unwrap_or_default(),
                    r#type: r#type__.unwrap_or_default(),
                    action: action__.unwrap_or_default(),
                    result: result__.unwrap_or_default(),
                    occurred_at: occurred_at__,
                    recorded_at: recorded_at__,
                    backfill: backfill__.unwrap_or_default(),
                    actor: actor__.unwrap_or_default(),
                    author_association: author_association__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    commit_sha: commit_sha__.unwrap_or_default(),
                    branch: branch__.unwrap_or_default(),
                    head_repo: head_repo__.unwrap_or_default(),
                    number: number__.unwrap_or_default(),
                    run_id: run_id__.unwrap_or_default(),
                    run_attempt: run_attempt__.unwrap_or_default(),
                    tag: tag__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    forge_extra: forge_extra__,
                    target_branch: target_branch__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UpstreamEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpstreamEventPage {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.events.is_empty() {
            len += 1;
        }
        if !self.feed_id.is_empty() {
            len += 1;
        }
        if self.next_after != 0 {
            len += 1;
        }
        if self.oldest_seq != 0 {
            len += 1;
        }
        if self.latest_seq != 0 {
            len += 1;
        }
        if self.has_more {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UpstreamEventPage", len)?;
        if !self.events.is_empty() {
            struct_ser.serialize_field("events", &self.events)?;
        }
        if !self.feed_id.is_empty() {
            struct_ser.serialize_field("feed_id", &self.feed_id)?;
        }
        if self.next_after != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("next_after", ToString::to_string(&self.next_after).as_str())?;
        }
        if self.oldest_seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("oldest_seq", ToString::to_string(&self.oldest_seq).as_str())?;
        }
        if self.latest_seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("latest_seq", ToString::to_string(&self.latest_seq).as_str())?;
        }
        if self.has_more {
            struct_ser.serialize_field("has_more", &self.has_more)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpstreamEventPage {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "events",
            "feed_id",
            "feedId",
            "next_after",
            "nextAfter",
            "oldest_seq",
            "oldestSeq",
            "latest_seq",
            "latestSeq",
            "has_more",
            "hasMore",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Events,
            FeedId,
            NextAfter,
            OldestSeq,
            LatestSeq,
            HasMore,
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
                            "events" => Ok(GeneratedField::Events),
                            "feedId" | "feed_id" => Ok(GeneratedField::FeedId),
                            "nextAfter" | "next_after" => Ok(GeneratedField::NextAfter),
                            "oldestSeq" | "oldest_seq" => Ok(GeneratedField::OldestSeq),
                            "latestSeq" | "latest_seq" => Ok(GeneratedField::LatestSeq),
                            "hasMore" | "has_more" => Ok(GeneratedField::HasMore),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpstreamEventPage;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UpstreamEventPage")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpstreamEventPage, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut events__ = None;
                let mut feed_id__ = None;
                let mut next_after__ = None;
                let mut oldest_seq__ = None;
                let mut latest_seq__ = None;
                let mut has_more__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Events => {
                            if events__.is_some() {
                                return Err(serde::de::Error::duplicate_field("events"));
                            }
                            events__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FeedId => {
                            if feed_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("feedId"));
                            }
                            feed_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NextAfter => {
                            if next_after__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nextAfter"));
                            }
                            next_after__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::OldestSeq => {
                            if oldest_seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("oldestSeq"));
                            }
                            oldest_seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::LatestSeq => {
                            if latest_seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("latestSeq"));
                            }
                            latest_seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::HasMore => {
                            if has_more__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hasMore"));
                            }
                            has_more__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpstreamEventPage {
                    events: events__.unwrap_or_default(),
                    feed_id: feed_id__.unwrap_or_default(),
                    next_after: next_after__.unwrap_or_default(),
                    oldest_seq: oldest_seq__.unwrap_or_default(),
                    latest_seq: latest_seq__.unwrap_or_default(),
                    has_more: has_more__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UpstreamEventPage", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpstreamPullRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.number != 0 {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.merged {
            len += 1;
        }
        if self.draft {
            len += 1;
        }
        if !self.author.is_empty() {
            len += 1;
        }
        if !self.author_association.is_empty() {
            len += 1;
        }
        if !self.source_branch.is_empty() {
            len += 1;
        }
        if !self.target_branch.is_empty() {
            len += 1;
        }
        if !self.head_sha.is_empty() {
            len += 1;
        }
        if !self.base_sha.is_empty() {
            len += 1;
        }
        if !self.merge_sha.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.head_repo.is_empty() {
            len += 1;
        }
        if self.mergeable.is_some() {
            len += 1;
        }
        if !self.mergeable_state.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.merged_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UpstreamPullRequest", len)?;
        if self.number != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("number", ToString::to_string(&self.number).as_str())?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if self.merged {
            struct_ser.serialize_field("merged", &self.merged)?;
        }
        if self.draft {
            struct_ser.serialize_field("draft", &self.draft)?;
        }
        if !self.author.is_empty() {
            struct_ser.serialize_field("author", &self.author)?;
        }
        if !self.author_association.is_empty() {
            struct_ser.serialize_field("author_association", &self.author_association)?;
        }
        if !self.source_branch.is_empty() {
            struct_ser.serialize_field("source_branch", &self.source_branch)?;
        }
        if !self.target_branch.is_empty() {
            struct_ser.serialize_field("target_branch", &self.target_branch)?;
        }
        if !self.head_sha.is_empty() {
            struct_ser.serialize_field("head_sha", &self.head_sha)?;
        }
        if !self.base_sha.is_empty() {
            struct_ser.serialize_field("base_sha", &self.base_sha)?;
        }
        if !self.merge_sha.is_empty() {
            struct_ser.serialize_field("merge_sha", &self.merge_sha)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.head_repo.is_empty() {
            struct_ser.serialize_field("head_repo", &self.head_repo)?;
        }
        if let Some(v) = self.mergeable.as_ref() {
            struct_ser.serialize_field("mergeable", v)?;
        }
        if !self.mergeable_state.is_empty() {
            struct_ser.serialize_field("mergeable_state", &self.mergeable_state)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.merged_at.as_ref() {
            struct_ser.serialize_field("merged_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpstreamPullRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "number",
            "title",
            "body",
            "state",
            "merged",
            "draft",
            "author",
            "author_association",
            "authorAssociation",
            "source_branch",
            "sourceBranch",
            "target_branch",
            "targetBranch",
            "head_sha",
            "headSha",
            "base_sha",
            "baseSha",
            "merge_sha",
            "mergeSha",
            "url",
            "head_repo",
            "headRepo",
            "mergeable",
            "mergeable_state",
            "mergeableState",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "merged_at",
            "mergedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Number,
            Title,
            Body,
            State,
            Merged,
            Draft,
            Author,
            AuthorAssociation,
            SourceBranch,
            TargetBranch,
            HeadSha,
            BaseSha,
            MergeSha,
            Url,
            HeadRepo,
            Mergeable,
            MergeableState,
            CreatedAt,
            UpdatedAt,
            MergedAt,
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
                            "number" => Ok(GeneratedField::Number),
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "state" => Ok(GeneratedField::State),
                            "merged" => Ok(GeneratedField::Merged),
                            "draft" => Ok(GeneratedField::Draft),
                            "author" => Ok(GeneratedField::Author),
                            "authorAssociation" | "author_association" => Ok(GeneratedField::AuthorAssociation),
                            "sourceBranch" | "source_branch" => Ok(GeneratedField::SourceBranch),
                            "targetBranch" | "target_branch" => Ok(GeneratedField::TargetBranch),
                            "headSha" | "head_sha" => Ok(GeneratedField::HeadSha),
                            "baseSha" | "base_sha" => Ok(GeneratedField::BaseSha),
                            "mergeSha" | "merge_sha" => Ok(GeneratedField::MergeSha),
                            "url" => Ok(GeneratedField::Url),
                            "headRepo" | "head_repo" => Ok(GeneratedField::HeadRepo),
                            "mergeable" => Ok(GeneratedField::Mergeable),
                            "mergeableState" | "mergeable_state" => Ok(GeneratedField::MergeableState),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "mergedAt" | "merged_at" => Ok(GeneratedField::MergedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpstreamPullRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UpstreamPullRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpstreamPullRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut number__ = None;
                let mut title__ = None;
                let mut body__ = None;
                let mut state__ = None;
                let mut merged__ = None;
                let mut draft__ = None;
                let mut author__ = None;
                let mut author_association__ = None;
                let mut source_branch__ = None;
                let mut target_branch__ = None;
                let mut head_sha__ = None;
                let mut base_sha__ = None;
                let mut merge_sha__ = None;
                let mut url__ = None;
                let mut head_repo__ = None;
                let mut mergeable__ = None;
                let mut mergeable_state__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut merged_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Number => {
                            if number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("number"));
                            }
                            number__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Merged => {
                            if merged__.is_some() {
                                return Err(serde::de::Error::duplicate_field("merged"));
                            }
                            merged__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Draft => {
                            if draft__.is_some() {
                                return Err(serde::de::Error::duplicate_field("draft"));
                            }
                            draft__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Author => {
                            if author__.is_some() {
                                return Err(serde::de::Error::duplicate_field("author"));
                            }
                            author__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AuthorAssociation => {
                            if author_association__.is_some() {
                                return Err(serde::de::Error::duplicate_field("authorAssociation"));
                            }
                            author_association__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourceBranch => {
                            if source_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceBranch"));
                            }
                            source_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetBranch => {
                            if target_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetBranch"));
                            }
                            target_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeadSha => {
                            if head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headSha"));
                            }
                            head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BaseSha => {
                            if base_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("baseSha"));
                            }
                            base_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MergeSha => {
                            if merge_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeSha"));
                            }
                            merge_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeadRepo => {
                            if head_repo__.is_some() {
                                return Err(serde::de::Error::duplicate_field("headRepo"));
                            }
                            head_repo__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Mergeable => {
                            if mergeable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeable"));
                            }
                            mergeable__ = map_.next_value()?;
                        }
                        GeneratedField::MergeableState => {
                            if mergeable_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergeableState"));
                            }
                            mergeable_state__ = Some(map_.next_value()?);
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
                        GeneratedField::MergedAt => {
                            if merged_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mergedAt"));
                            }
                            merged_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpstreamPullRequest {
                    number: number__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    merged: merged__.unwrap_or_default(),
                    draft: draft__.unwrap_or_default(),
                    author: author__.unwrap_or_default(),
                    author_association: author_association__.unwrap_or_default(),
                    source_branch: source_branch__.unwrap_or_default(),
                    target_branch: target_branch__.unwrap_or_default(),
                    head_sha: head_sha__.unwrap_or_default(),
                    base_sha: base_sha__.unwrap_or_default(),
                    merge_sha: merge_sha__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    head_repo: head_repo__.unwrap_or_default(),
                    mergeable: mergeable__,
                    mergeable_state: mergeable_state__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    merged_at: merged_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UpstreamPullRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UserRef {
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
        if !self.username.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.UserRef", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.username.is_empty() {
            struct_ser.serialize_field("username", &self.username)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UserRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "username",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Username,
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
                            "username" => Ok(GeneratedField::Username),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UserRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.UserRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UserRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut username__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Username => {
                            if username__.is_some() {
                                return Err(serde::de::Error::duplicate_field("username"));
                            }
                            username__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UserRef {
                    id: id__.unwrap_or_default(),
                    username: username__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.UserRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundleBuild {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.receipt.is_some() {
            len += 1;
        }
        if !self.live_channels.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundleBuild", len)?;
        if let Some(v) = self.receipt.as_ref() {
            struct_ser.serialize_field("receipt", v)?;
        }
        if !self.live_channels.is_empty() {
            struct_ser.serialize_field("live_channels", &self.live_channels)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundleBuild {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "receipt",
            "live_channels",
            "liveChannels",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Receipt,
            LiveChannels,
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
                            "receipt" => Ok(GeneratedField::Receipt),
                            "liveChannels" | "live_channels" => Ok(GeneratedField::LiveChannels),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundleBuild;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundleBuild")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundleBuild, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut receipt__ = None;
                let mut live_channels__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Receipt => {
                            if receipt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("receipt"));
                            }
                            receipt__ = map_.next_value()?;
                        }
                        GeneratedField::LiveChannels => {
                            if live_channels__.is_some() {
                                return Err(serde::de::Error::duplicate_field("liveChannels"));
                            }
                            live_channels__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundleBuild {
                    receipt: receipt__,
                    live_channels: live_channels__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundleBuild", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundleControl {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.input.is_empty() {
            len += 1;
        }
        if !self.action.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundleControl", len)?;
        if !self.input.is_empty() {
            struct_ser.serialize_field("input", &self.input)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundleControl {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "input",
            "action",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Input,
            Action,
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
                            "input" => Ok(GeneratedField::Input),
                            "action" => Ok(GeneratedField::Action),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundleControl;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundleControl")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundleControl, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut input__ = None;
                let mut action__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Input => {
                            if input__.is_some() {
                                return Err(serde::de::Error::duplicate_field("input"));
                            }
                            input__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundleControl {
                    input: input__.unwrap_or_default(),
                    action: action__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundleControl", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundleError {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.message.is_empty() {
            len += 1;
        }
        if self.current_promotion.is_some() {
            len += 1;
        }
        if self.existing_receipt.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundleError", len)?;
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if let Some(v) = self.current_promotion.as_ref() {
            struct_ser.serialize_field("current_promotion", v)?;
        }
        if let Some(v) = self.existing_receipt.as_ref() {
            struct_ser.serialize_field("existing_receipt", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundleError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "message",
            "current_promotion",
            "currentPromotion",
            "existing_receipt",
            "existingReceipt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            Message,
            CurrentPromotion,
            ExistingReceipt,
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
                            "currentPromotion" | "current_promotion" => Ok(GeneratedField::CurrentPromotion),
                            "existingReceipt" | "existing_receipt" => Ok(GeneratedField::ExistingReceipt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundleError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundleError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundleError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut message__ = None;
                let mut current_promotion__ = None;
                let mut existing_receipt__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentPromotion => {
                            if current_promotion__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentPromotion"));
                            }
                            current_promotion__ = map_.next_value()?;
                        }
                        GeneratedField::ExistingReceipt => {
                            if existing_receipt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("existingReceipt"));
                            }
                            existing_receipt__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundleError {
                    code: code__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    current_promotion: current_promotion__,
                    existing_receipt: existing_receipt__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundleError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundleFile {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.path.is_empty() {
            len += 1;
        }
        if !self.sha256.is_empty() {
            len += 1;
        }
        if self.size != 0 {
            len += 1;
        }
        if !self.media_type.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundleFile", len)?;
        if !self.path.is_empty() {
            struct_ser.serialize_field("path", &self.path)?;
        }
        if !self.sha256.is_empty() {
            struct_ser.serialize_field("sha256", &self.sha256)?;
        }
        if self.size != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("size", ToString::to_string(&self.size).as_str())?;
        }
        if !self.media_type.is_empty() {
            struct_ser.serialize_field("media_type", &self.media_type)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundleFile {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "path",
            "sha256",
            "size",
            "media_type",
            "mediaType",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Path,
            Sha256,
            Size,
            MediaType,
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
                            "path" => Ok(GeneratedField::Path),
                            "sha256" => Ok(GeneratedField::Sha256),
                            "size" => Ok(GeneratedField::Size),
                            "mediaType" | "media_type" => Ok(GeneratedField::MediaType),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundleFile;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundleFile")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundleFile, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut path__ = None;
                let mut sha256__ = None;
                let mut size__ = None;
                let mut media_type__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Path => {
                            if path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("path"));
                            }
                            path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sha256 => {
                            if sha256__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha256"));
                            }
                            sha256__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Size => {
                            if size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("size"));
                            }
                            size__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MediaType => {
                            if media_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("mediaType"));
                            }
                            media_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundleFile {
                    path: path__.unwrap_or_default(),
                    sha256: sha256__.unwrap_or_default(),
                    size: size__.unwrap_or_default(),
                    media_type: media_type__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundleFile", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundleLaunch {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.entry_point.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.cover.is_empty() {
            len += 1;
        }
        if !self.controls.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundleLaunch", len)?;
        if !self.entry_point.is_empty() {
            struct_ser.serialize_field("entry_point", &self.entry_point)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.cover.is_empty() {
            struct_ser.serialize_field("cover", &self.cover)?;
        }
        if !self.controls.is_empty() {
            struct_ser.serialize_field("controls", &self.controls)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundleLaunch {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "entry_point",
            "entryPoint",
            "title",
            "cover",
            "controls",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            EntryPoint,
            Title,
            Cover,
            Controls,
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
                            "entryPoint" | "entry_point" => Ok(GeneratedField::EntryPoint),
                            "title" => Ok(GeneratedField::Title),
                            "cover" => Ok(GeneratedField::Cover),
                            "controls" => Ok(GeneratedField::Controls),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundleLaunch;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundleLaunch")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundleLaunch, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut entry_point__ = None;
                let mut title__ = None;
                let mut cover__ = None;
                let mut controls__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::EntryPoint => {
                            if entry_point__.is_some() {
                                return Err(serde::de::Error::duplicate_field("entryPoint"));
                            }
                            entry_point__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Cover => {
                            if cover__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cover"));
                            }
                            cover__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Controls => {
                            if controls__.is_some() {
                                return Err(serde::de::Error::duplicate_field("controls"));
                            }
                            controls__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundleLaunch {
                    entry_point: entry_point__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    cover: cover__.unwrap_or_default(),
                    controls: controls__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundleLaunch", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundleManifest {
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
        if self.launch.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundleManifest", len)?;
        if !self.files.is_empty() {
            struct_ser.serialize_field("files", &self.files)?;
        }
        if let Some(v) = self.launch.as_ref() {
            struct_ser.serialize_field("launch", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundleManifest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "files",
            "launch",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Files,
            Launch,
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
                            "launch" => Ok(GeneratedField::Launch),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundleManifest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundleManifest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundleManifest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut files__ = None;
                let mut launch__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Files => {
                            if files__.is_some() {
                                return Err(serde::de::Error::duplicate_field("files"));
                            }
                            files__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Launch => {
                            if launch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("launch"));
                            }
                            launch__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundleManifest {
                    files: files__.unwrap_or_default(),
                    launch: launch__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundleManifest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundlePromotion {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.game_id.is_empty() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if self.revision != 0 {
            len += 1;
        }
        if !self.source_sha.is_empty() {
            len += 1;
        }
        if self.promoted_at.is_some() {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundlePromotion", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.game_id.is_empty() {
            struct_ser.serialize_field("game_id", &self.game_id)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if self.revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("revision", ToString::to_string(&self.revision).as_str())?;
        }
        if !self.source_sha.is_empty() {
            struct_ser.serialize_field("source_sha", &self.source_sha)?;
        }
        if let Some(v) = self.promoted_at.as_ref() {
            struct_ser.serialize_field("promoted_at", v)?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundlePromotion {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "game_id",
            "gameId",
            "channel",
            "digest",
            "revision",
            "source_sha",
            "sourceSha",
            "promoted_at",
            "promotedAt",
            "app_id",
            "appId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            GameId,
            Channel,
            Digest,
            Revision,
            SourceSha,
            PromotedAt,
            AppId,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "gameId" | "game_id" => Ok(GeneratedField::GameId),
                            "channel" => Ok(GeneratedField::Channel),
                            "digest" => Ok(GeneratedField::Digest),
                            "revision" => Ok(GeneratedField::Revision),
                            "sourceSha" | "source_sha" => Ok(GeneratedField::SourceSha),
                            "promotedAt" | "promoted_at" => Ok(GeneratedField::PromotedAt),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundlePromotion;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundlePromotion")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundlePromotion, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut game_id__ = None;
                let mut channel__ = None;
                let mut digest__ = None;
                let mut revision__ = None;
                let mut source_sha__ = None;
                let mut promoted_at__ = None;
                let mut app_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Revision => {
                            if revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revision"));
                            }
                            revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SourceSha => {
                            if source_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceSha"));
                            }
                            source_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PromotedAt => {
                            if promoted_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("promotedAt"));
                            }
                            promoted_at__ = map_.next_value()?;
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundlePromotion {
                    project_id: project_id__.unwrap_or_default(),
                    game_id: game_id__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    revision: revision__.unwrap_or_default(),
                    source_sha: source_sha__.unwrap_or_default(),
                    promoted_at: promoted_at__,
                    app_id: app_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundlePromotion", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundleReceipt {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.game_id.is_empty() {
            len += 1;
        }
        if !self.source_sha.is_empty() {
            len += 1;
        }
        if !self.job_id.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if self.uploaded_at.is_some() {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundleReceipt", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.game_id.is_empty() {
            struct_ser.serialize_field("game_id", &self.game_id)?;
        }
        if !self.source_sha.is_empty() {
            struct_ser.serialize_field("source_sha", &self.source_sha)?;
        }
        if !self.job_id.is_empty() {
            struct_ser.serialize_field("job_id", &self.job_id)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if let Some(v) = self.uploaded_at.as_ref() {
            struct_ser.serialize_field("uploaded_at", v)?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundleReceipt {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "game_id",
            "gameId",
            "source_sha",
            "sourceSha",
            "job_id",
            "jobId",
            "digest",
            "uploaded_at",
            "uploadedAt",
            "app_id",
            "appId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            GameId,
            SourceSha,
            JobId,
            Digest,
            UploadedAt,
            AppId,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "gameId" | "game_id" => Ok(GeneratedField::GameId),
                            "sourceSha" | "source_sha" => Ok(GeneratedField::SourceSha),
                            "jobId" | "job_id" => Ok(GeneratedField::JobId),
                            "digest" => Ok(GeneratedField::Digest),
                            "uploadedAt" | "uploaded_at" => Ok(GeneratedField::UploadedAt),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundleReceipt;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundleReceipt")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundleReceipt, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut game_id__ = None;
                let mut source_sha__ = None;
                let mut job_id__ = None;
                let mut digest__ = None;
                let mut uploaded_at__ = None;
                let mut app_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::SourceSha => {
                            if source_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceSha"));
                            }
                            source_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::JobId => {
                            if job_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("jobId"));
                            }
                            job_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UploadedAt => {
                            if uploaded_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uploadedAt"));
                            }
                            uploaded_at__ = map_.next_value()?;
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundleReceipt {
                    project_id: project_id__.unwrap_or_default(),
                    game_id: game_id__.unwrap_or_default(),
                    source_sha: source_sha__.unwrap_or_default(),
                    job_id: job_id__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    uploaded_at: uploaded_at__,
                    app_id: app_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundleReceipt", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundleReleaseTarget {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.game_id.is_empty() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.source_sha.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if self.expected_prior_revision.is_some() {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundleReleaseTarget", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.game_id.is_empty() {
            struct_ser.serialize_field("game_id", &self.game_id)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.source_sha.is_empty() {
            struct_ser.serialize_field("source_sha", &self.source_sha)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if let Some(v) = self.expected_prior_revision.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("expected_prior_revision", ToString::to_string(&v).as_str())?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundleReleaseTarget {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "game_id",
            "gameId",
            "channel",
            "source_sha",
            "sourceSha",
            "digest",
            "expected_prior_revision",
            "expectedPriorRevision",
            "app_id",
            "appId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            GameId,
            Channel,
            SourceSha,
            Digest,
            ExpectedPriorRevision,
            AppId,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "gameId" | "game_id" => Ok(GeneratedField::GameId),
                            "channel" => Ok(GeneratedField::Channel),
                            "sourceSha" | "source_sha" => Ok(GeneratedField::SourceSha),
                            "digest" => Ok(GeneratedField::Digest),
                            "expectedPriorRevision" | "expected_prior_revision" => Ok(GeneratedField::ExpectedPriorRevision),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundleReleaseTarget;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundleReleaseTarget")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundleReleaseTarget, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut game_id__ = None;
                let mut channel__ = None;
                let mut source_sha__ = None;
                let mut digest__ = None;
                let mut expected_prior_revision__ = None;
                let mut app_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourceSha => {
                            if source_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourceSha"));
                            }
                            source_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedPriorRevision => {
                            if expected_prior_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedPriorRevision"));
                            }
                            expected_prior_revision__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundleReleaseTarget {
                    project_id: project_id__.unwrap_or_default(),
                    game_id: game_id__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    source_sha: source_sha__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    expected_prior_revision: expected_prior_revision__,
                    app_id: app_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundleReleaseTarget", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebBundleVisibility {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.game_id.is_empty() {
            len += 1;
        }
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.visibility.is_empty() {
            len += 1;
        }
        if self.updated_by.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.can_change {
            len += 1;
        }
        if !self.app_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WebBundleVisibility", len)?;
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.game_id.is_empty() {
            struct_ser.serialize_field("game_id", &self.game_id)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.visibility.is_empty() {
            struct_ser.serialize_field("visibility", &self.visibility)?;
        }
        if let Some(v) = self.updated_by.as_ref() {
            struct_ser.serialize_field("updated_by", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if self.can_change {
            struct_ser.serialize_field("can_change", &self.can_change)?;
        }
        if !self.app_id.is_empty() {
            struct_ser.serialize_field("app_id", &self.app_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebBundleVisibility {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "project_id",
            "projectId",
            "game_id",
            "gameId",
            "channel",
            "visibility",
            "updated_by",
            "updatedBy",
            "updated_at",
            "updatedAt",
            "can_change",
            "canChange",
            "app_id",
            "appId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ProjectId,
            GameId,
            Channel,
            Visibility,
            UpdatedBy,
            UpdatedAt,
            CanChange,
            AppId,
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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "gameId" | "game_id" => Ok(GeneratedField::GameId),
                            "channel" => Ok(GeneratedField::Channel),
                            "visibility" => Ok(GeneratedField::Visibility),
                            "updatedBy" | "updated_by" => Ok(GeneratedField::UpdatedBy),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "canChange" | "can_change" => Ok(GeneratedField::CanChange),
                            "appId" | "app_id" => Ok(GeneratedField::AppId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebBundleVisibility;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WebBundleVisibility")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebBundleVisibility, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut project_id__ = None;
                let mut game_id__ = None;
                let mut channel__ = None;
                let mut visibility__ = None;
                let mut updated_by__ = None;
                let mut updated_at__ = None;
                let mut can_change__ = None;
                let mut app_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Visibility => {
                            if visibility__.is_some() {
                                return Err(serde::de::Error::duplicate_field("visibility"));
                            }
                            visibility__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdatedBy => {
                            if updated_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedBy"));
                            }
                            updated_by__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::CanChange => {
                            if can_change__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canChange"));
                            }
                            can_change__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppId => {
                            if app_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appId"));
                            }
                            app_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebBundleVisibility {
                    project_id: project_id__.unwrap_or_default(),
                    game_id: game_id__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    visibility: visibility__.unwrap_or_default(),
                    updated_by: updated_by__,
                    updated_at: updated_at__,
                    can_change: can_change__.unwrap_or_default(),
                    app_id: app_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WebBundleVisibility", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WithdrawAppStateInvitationRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.invitation_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WithdrawAppStateInvitationRequest", len)?;
        if !self.invitation_id.is_empty() {
            struct_ser.serialize_field("invitation_id", &self.invitation_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WithdrawAppStateInvitationRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "invitation_id",
            "invitationId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InvitationId,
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
                            "invitationId" | "invitation_id" => Ok(GeneratedField::InvitationId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WithdrawAppStateInvitationRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WithdrawAppStateInvitationRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WithdrawAppStateInvitationRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut invitation_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InvitationId => {
                            if invitation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("invitationId"));
                            }
                            invitation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WithdrawAppStateInvitationRequest {
                    invitation_id: invitation_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WithdrawAppStateInvitationRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WithdrawAppStateInvitationResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.invitation.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.combine.v1.WithdrawAppStateInvitationResponse", len)?;
        if let Some(v) = self.invitation.as_ref() {
            struct_ser.serialize_field("invitation", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WithdrawAppStateInvitationResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "invitation",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Invitation,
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
                            "invitation" => Ok(GeneratedField::Invitation),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WithdrawAppStateInvitationResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.combine.v1.WithdrawAppStateInvitationResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WithdrawAppStateInvitationResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut invitation__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Invitation => {
                            if invitation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("invitation"));
                            }
                            invitation__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WithdrawAppStateInvitationResponse {
                    invitation: invitation__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.combine.v1.WithdrawAppStateInvitationResponse", FIELDS, GeneratedVisitor)
    }
}
