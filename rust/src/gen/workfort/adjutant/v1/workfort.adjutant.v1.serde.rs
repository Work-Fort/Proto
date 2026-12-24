// @generated
impl serde::Serialize for AgentStateChanged {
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
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.agent_name.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.previous_state.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.since.is_some() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if self.ready {
            len += 1;
        }
        if self.healthy {
            len += 1;
        }
        if !self.unhealthy_reason.is_empty() {
            len += 1;
        }
        if self.unhealthy_since.is_some() {
            len += 1;
        }
        if !self.unhealthy_detail.is_empty() {
            len += 1;
        }
        if self.profile_revision != 0 {
            len += 1;
        }
        if self.awaiting_sign_in {
            len += 1;
        }
        if !self.boot_error.is_empty() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if !self.adjutant_version.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.AgentStateChanged", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.previous_state.is_empty() {
            struct_ser.serialize_field("previous_state", &self.previous_state)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.since.as_ref() {
            struct_ser.serialize_field("since", v)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if self.ready {
            struct_ser.serialize_field("ready", &self.ready)?;
        }
        if self.healthy {
            struct_ser.serialize_field("healthy", &self.healthy)?;
        }
        if !self.unhealthy_reason.is_empty() {
            struct_ser.serialize_field("unhealthy_reason", &self.unhealthy_reason)?;
        }
        if let Some(v) = self.unhealthy_since.as_ref() {
            struct_ser.serialize_field("unhealthy_since", v)?;
        }
        if !self.unhealthy_detail.is_empty() {
            struct_ser.serialize_field("unhealthy_detail", &self.unhealthy_detail)?;
        }
        if self.profile_revision != 0 {
            struct_ser.serialize_field("profile_revision", &self.profile_revision)?;
        }
        if self.awaiting_sign_in {
            struct_ser.serialize_field("awaiting_sign_in", &self.awaiting_sign_in)?;
        }
        if !self.boot_error.is_empty() {
            struct_ser.serialize_field("boot_error", &self.boot_error)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if !self.adjutant_version.is_empty() {
            struct_ser.serialize_field("adjutant_version", &self.adjutant_version)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentStateChanged {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "agent_id",
            "agentId",
            "agent_name",
            "agentName",
            "runtime",
            "previous_state",
            "previousState",
            "state",
            "since",
            "occurred_at",
            "occurredAt",
            "ready",
            "healthy",
            "unhealthy_reason",
            "unhealthyReason",
            "unhealthy_since",
            "unhealthySince",
            "unhealthy_detail",
            "unhealthyDetail",
            "profile_revision",
            "profileRevision",
            "awaiting_sign_in",
            "awaitingSignIn",
            "boot_error",
            "bootError",
            "labels",
            "metadata",
            "adjutant_version",
            "adjutantVersion",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            AgentId,
            AgentName,
            Runtime,
            PreviousState,
            State,
            Since,
            OccurredAt,
            Ready,
            Healthy,
            UnhealthyReason,
            UnhealthySince,
            UnhealthyDetail,
            ProfileRevision,
            AwaitingSignIn,
            BootError,
            Labels,
            Metadata,
            AdjutantVersion,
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
                            "meta" => Ok(GeneratedField::Meta),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "previousState" | "previous_state" => Ok(GeneratedField::PreviousState),
                            "state" => Ok(GeneratedField::State),
                            "since" => Ok(GeneratedField::Since),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
                            "ready" => Ok(GeneratedField::Ready),
                            "healthy" => Ok(GeneratedField::Healthy),
                            "unhealthyReason" | "unhealthy_reason" => Ok(GeneratedField::UnhealthyReason),
                            "unhealthySince" | "unhealthy_since" => Ok(GeneratedField::UnhealthySince),
                            "unhealthyDetail" | "unhealthy_detail" => Ok(GeneratedField::UnhealthyDetail),
                            "profileRevision" | "profile_revision" => Ok(GeneratedField::ProfileRevision),
                            "awaitingSignIn" | "awaiting_sign_in" => Ok(GeneratedField::AwaitingSignIn),
                            "bootError" | "boot_error" => Ok(GeneratedField::BootError),
                            "labels" => Ok(GeneratedField::Labels),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "adjutantVersion" | "adjutant_version" => Ok(GeneratedField::AdjutantVersion),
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
            type Value = AgentStateChanged;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.AgentStateChanged")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentStateChanged, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut runtime__ = None;
                let mut previous_state__ = None;
                let mut state__ = None;
                let mut since__ = None;
                let mut occurred_at__ = None;
                let mut ready__ = None;
                let mut healthy__ = None;
                let mut unhealthy_reason__ = None;
                let mut unhealthy_since__ = None;
                let mut unhealthy_detail__ = None;
                let mut profile_revision__ = None;
                let mut awaiting_sign_in__ = None;
                let mut boot_error__ = None;
                let mut labels__ = None;
                let mut metadata__ = None;
                let mut adjutant_version__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentName => {
                            if agent_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentName"));
                            }
                            agent_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PreviousState => {
                            if previous_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("previousState"));
                            }
                            previous_state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Since => {
                            if since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("since"));
                            }
                            since__ = map_.next_value()?;
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
                        }
                        GeneratedField::Ready => {
                            if ready__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ready"));
                            }
                            ready__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Healthy => {
                            if healthy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("healthy"));
                            }
                            healthy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnhealthyReason => {
                            if unhealthy_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthyReason"));
                            }
                            unhealthy_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnhealthySince => {
                            if unhealthy_since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthySince"));
                            }
                            unhealthy_since__ = map_.next_value()?;
                        }
                        GeneratedField::UnhealthyDetail => {
                            if unhealthy_detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthyDetail"));
                            }
                            unhealthy_detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProfileRevision => {
                            if profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profileRevision"));
                            }
                            profile_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::AwaitingSignIn => {
                            if awaiting_sign_in__.is_some() {
                                return Err(serde::de::Error::duplicate_field("awaitingSignIn"));
                            }
                            awaiting_sign_in__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BootError => {
                            if boot_error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bootError"));
                            }
                            boot_error__ = Some(map_.next_value()?);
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
                        GeneratedField::AdjutantVersion => {
                            if adjutant_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("adjutantVersion"));
                            }
                            adjutant_version__ = Some(map_.next_value()?);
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
                Ok(AgentStateChanged {
                    meta: meta__,
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    previous_state: previous_state__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    since: since__,
                    occurred_at: occurred_at__,
                    ready: ready__.unwrap_or_default(),
                    healthy: healthy__.unwrap_or_default(),
                    unhealthy_reason: unhealthy_reason__.unwrap_or_default(),
                    unhealthy_since: unhealthy_since__,
                    unhealthy_detail: unhealthy_detail__.unwrap_or_default(),
                    profile_revision: profile_revision__.unwrap_or_default(),
                    awaiting_sign_in: awaiting_sign_in__.unwrap_or_default(),
                    boot_error: boot_error__.unwrap_or_default(),
                    labels: labels__.unwrap_or_default(),
                    metadata: metadata__,
                    adjutant_version: adjutant_version__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.AgentStateChanged", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DrainBackgroundTask {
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
        if !self.name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.DrainBackgroundTask", len)?;
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DrainBackgroundTask {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "type",
            "name",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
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
                            "type" => Ok(GeneratedField::Type),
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
            type Value = DrainBackgroundTask;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.DrainBackgroundTask")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DrainBackgroundTask, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                let mut name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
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
                Ok(DrainBackgroundTask {
                    r#type: r#type__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.DrainBackgroundTask", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DrainStatus {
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
        if self.since.is_some() {
            len += 1;
        }
        if self.profile_revision.is_some() {
            len += 1;
        }
        if self.ready.is_some() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if self.healthy.is_some() {
            len += 1;
        }
        if !self.unhealthy_reason.is_empty() {
            len += 1;
        }
        if self.unhealthy_since.is_some() {
            len += 1;
        }
        if !self.unhealthy_detail.is_empty() {
            len += 1;
        }
        if !self.auth_refs.is_empty() {
            len += 1;
        }
        if !self.secret_refs.is_empty() {
            len += 1;
        }
        if !self.background_tasks.is_empty() {
            len += 1;
        }
        if self.background_task_count.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.DrainStatus", len)?;
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.since.as_ref() {
            struct_ser.serialize_field("since", v)?;
        }
        if let Some(v) = self.profile_revision.as_ref() {
            struct_ser.serialize_field("profile_revision", v)?;
        }
        if let Some(v) = self.ready.as_ref() {
            struct_ser.serialize_field("ready", v)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if let Some(v) = self.healthy.as_ref() {
            struct_ser.serialize_field("healthy", v)?;
        }
        if !self.unhealthy_reason.is_empty() {
            struct_ser.serialize_field("unhealthy_reason", &self.unhealthy_reason)?;
        }
        if let Some(v) = self.unhealthy_since.as_ref() {
            struct_ser.serialize_field("unhealthy_since", v)?;
        }
        if !self.unhealthy_detail.is_empty() {
            struct_ser.serialize_field("unhealthy_detail", &self.unhealthy_detail)?;
        }
        if !self.auth_refs.is_empty() {
            struct_ser.serialize_field("auth_refs", &self.auth_refs)?;
        }
        if !self.secret_refs.is_empty() {
            struct_ser.serialize_field("secret_refs", &self.secret_refs)?;
        }
        if !self.background_tasks.is_empty() {
            struct_ser.serialize_field("background_tasks", &self.background_tasks)?;
        }
        if let Some(v) = self.background_task_count.as_ref() {
            struct_ser.serialize_field("background_task_count", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DrainStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "state",
            "since",
            "profile_revision",
            "profileRevision",
            "ready",
            "error",
            "healthy",
            "unhealthy_reason",
            "unhealthyReason",
            "unhealthy_since",
            "unhealthySince",
            "unhealthy_detail",
            "unhealthyDetail",
            "auth_refs",
            "authRefs",
            "secret_refs",
            "secretRefs",
            "background_tasks",
            "backgroundTasks",
            "background_task_count",
            "backgroundTaskCount",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            State,
            Since,
            ProfileRevision,
            Ready,
            Error,
            Healthy,
            UnhealthyReason,
            UnhealthySince,
            UnhealthyDetail,
            AuthRefs,
            SecretRefs,
            BackgroundTasks,
            BackgroundTaskCount,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "since" => Ok(GeneratedField::Since),
                            "profileRevision" | "profile_revision" => Ok(GeneratedField::ProfileRevision),
                            "ready" => Ok(GeneratedField::Ready),
                            "error" => Ok(GeneratedField::Error),
                            "healthy" => Ok(GeneratedField::Healthy),
                            "unhealthyReason" | "unhealthy_reason" => Ok(GeneratedField::UnhealthyReason),
                            "unhealthySince" | "unhealthy_since" => Ok(GeneratedField::UnhealthySince),
                            "unhealthyDetail" | "unhealthy_detail" => Ok(GeneratedField::UnhealthyDetail),
                            "authRefs" | "auth_refs" => Ok(GeneratedField::AuthRefs),
                            "secretRefs" | "secret_refs" => Ok(GeneratedField::SecretRefs),
                            "backgroundTasks" | "background_tasks" => Ok(GeneratedField::BackgroundTasks),
                            "backgroundTaskCount" | "background_task_count" => Ok(GeneratedField::BackgroundTaskCount),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DrainStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.DrainStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DrainStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut state__ = None;
                let mut since__ = None;
                let mut profile_revision__ = None;
                let mut ready__ = None;
                let mut error__ = None;
                let mut healthy__ = None;
                let mut unhealthy_reason__ = None;
                let mut unhealthy_since__ = None;
                let mut unhealthy_detail__ = None;
                let mut auth_refs__ = None;
                let mut secret_refs__ = None;
                let mut background_tasks__ = None;
                let mut background_task_count__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Since => {
                            if since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("since"));
                            }
                            since__ = map_.next_value()?;
                        }
                        GeneratedField::ProfileRevision => {
                            if profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profileRevision"));
                            }
                            profile_revision__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Ready => {
                            if ready__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ready"));
                            }
                            ready__ = map_.next_value()?;
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Healthy => {
                            if healthy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("healthy"));
                            }
                            healthy__ = map_.next_value()?;
                        }
                        GeneratedField::UnhealthyReason => {
                            if unhealthy_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthyReason"));
                            }
                            unhealthy_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnhealthySince => {
                            if unhealthy_since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthySince"));
                            }
                            unhealthy_since__ = map_.next_value()?;
                        }
                        GeneratedField::UnhealthyDetail => {
                            if unhealthy_detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthyDetail"));
                            }
                            unhealthy_detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AuthRefs => {
                            if auth_refs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("authRefs"));
                            }
                            auth_refs__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretRefs => {
                            if secret_refs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretRefs"));
                            }
                            secret_refs__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BackgroundTasks => {
                            if background_tasks__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backgroundTasks"));
                            }
                            background_tasks__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BackgroundTaskCount => {
                            if background_task_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("backgroundTaskCount"));
                            }
                            background_task_count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DrainStatus {
                    state: state__.unwrap_or_default(),
                    since: since__,
                    profile_revision: profile_revision__,
                    ready: ready__,
                    error: error__.unwrap_or_default(),
                    healthy: healthy__,
                    unhealthy_reason: unhealthy_reason__.unwrap_or_default(),
                    unhealthy_since: unhealthy_since__,
                    unhealthy_detail: unhealthy_detail__.unwrap_or_default(),
                    auth_refs: auth_refs__.unwrap_or_default(),
                    secret_refs: secret_refs__.unwrap_or_default(),
                    background_tasks: background_tasks__.unwrap_or_default(),
                    background_task_count: background_task_count__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.DrainStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RunnerControlStatus {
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
        if self.generation != 0 {
            len += 1;
        }
        if self.attempt.is_some() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if !self.detail.is_empty() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.RunnerControlStatus", len)?;
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
        }
        if self.generation != 0 {
            struct_ser.serialize_field("generation", &self.generation)?;
        }
        if let Some(v) = self.attempt.as_ref() {
            struct_ser.serialize_field("attempt", v)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if !self.detail.is_empty() {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RunnerControlStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "hold_id",
            "holdId",
            "generation",
            "attempt",
            "status",
            "reason",
            "detail",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            HoldId,
            Generation,
            Attempt,
            Status,
            Reason,
            Detail,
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
                            "holdId" | "hold_id" => Ok(GeneratedField::HoldId),
                            "generation" => Ok(GeneratedField::Generation),
                            "attempt" => Ok(GeneratedField::Attempt),
                            "status" => Ok(GeneratedField::Status),
                            "reason" => Ok(GeneratedField::Reason),
                            "detail" => Ok(GeneratedField::Detail),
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
            type Value = RunnerControlStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.RunnerControlStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RunnerControlStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut hold_id__ = None;
                let mut generation__ = None;
                let mut attempt__ = None;
                let mut status__ = None;
                let mut reason__ = None;
                let mut detail__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Attempt => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attempt"));
                            }
                            attempt__ = map_.next_value()?;
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = Some(map_.next_value()?);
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
                Ok(RunnerControlStatus {
                    hold_id: hold_id__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    attempt: attempt__,
                    status: status__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.RunnerControlStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RunnerInterrupt {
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
        if self.generation != 0 {
            len += 1;
        }
        if self.attempt.is_some() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.RunnerInterrupt", len)?;
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
        }
        if self.generation != 0 {
            struct_ser.serialize_field("generation", &self.generation)?;
        }
        if let Some(v) = self.attempt.as_ref() {
            struct_ser.serialize_field("attempt", v)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RunnerInterrupt {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "hold_id",
            "holdId",
            "generation",
            "attempt",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            HoldId,
            Generation,
            Attempt,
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
                            "generation" => Ok(GeneratedField::Generation),
                            "attempt" => Ok(GeneratedField::Attempt),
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
            type Value = RunnerInterrupt;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.RunnerInterrupt")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RunnerInterrupt, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut hold_id__ = None;
                let mut generation__ = None;
                let mut attempt__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Attempt => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attempt"));
                            }
                            attempt__ = map_.next_value()?;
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
                Ok(RunnerInterrupt {
                    hold_id: hold_id__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    attempt: attempt__,
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.RunnerInterrupt", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RunnerRelease {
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
        if self.generation != 0 {
            len += 1;
        }
        if self.attempt.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.RunnerRelease", len)?;
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
        }
        if self.generation != 0 {
            struct_ser.serialize_field("generation", &self.generation)?;
        }
        if let Some(v) = self.attempt.as_ref() {
            struct_ser.serialize_field("attempt", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RunnerRelease {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "hold_id",
            "holdId",
            "generation",
            "attempt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            HoldId,
            Generation,
            Attempt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "generation" => Ok(GeneratedField::Generation),
                            "attempt" => Ok(GeneratedField::Attempt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RunnerRelease;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.RunnerRelease")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RunnerRelease, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut hold_id__ = None;
                let mut generation__ = None;
                let mut attempt__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Generation => {
                            if generation__.is_some() {
                                return Err(serde::de::Error::duplicate_field("generation"));
                            }
                            generation__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Attempt => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attempt"));
                            }
                            attempt__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RunnerRelease {
                    hold_id: hold_id__.unwrap_or_default(),
                    generation: generation__.unwrap_or_default(),
                    attempt: attempt__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.RunnerRelease", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TokenCounts {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.input_tokens.is_some() {
            len += 1;
        }
        if self.output_tokens.is_some() {
            len += 1;
        }
        if self.total_tokens.is_some() {
            len += 1;
        }
        if self.cached_input_tokens.is_some() {
            len += 1;
        }
        if self.reasoning_tokens.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.TokenCounts", len)?;
        if let Some(v) = self.input_tokens.as_ref() {
            struct_ser.serialize_field("input_tokens", v)?;
        }
        if let Some(v) = self.output_tokens.as_ref() {
            struct_ser.serialize_field("output_tokens", v)?;
        }
        if let Some(v) = self.total_tokens.as_ref() {
            struct_ser.serialize_field("total_tokens", v)?;
        }
        if let Some(v) = self.cached_input_tokens.as_ref() {
            struct_ser.serialize_field("cached_input_tokens", v)?;
        }
        if let Some(v) = self.reasoning_tokens.as_ref() {
            struct_ser.serialize_field("reasoning_tokens", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TokenCounts {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "input_tokens",
            "inputTokens",
            "output_tokens",
            "outputTokens",
            "total_tokens",
            "totalTokens",
            "cached_input_tokens",
            "cachedInputTokens",
            "reasoning_tokens",
            "reasoningTokens",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            InputTokens,
            OutputTokens,
            TotalTokens,
            CachedInputTokens,
            ReasoningTokens,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "inputTokens" | "input_tokens" => Ok(GeneratedField::InputTokens),
                            "outputTokens" | "output_tokens" => Ok(GeneratedField::OutputTokens),
                            "totalTokens" | "total_tokens" => Ok(GeneratedField::TotalTokens),
                            "cachedInputTokens" | "cached_input_tokens" => Ok(GeneratedField::CachedInputTokens),
                            "reasoningTokens" | "reasoning_tokens" => Ok(GeneratedField::ReasoningTokens),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TokenCounts;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.TokenCounts")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TokenCounts, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut input_tokens__ = None;
                let mut output_tokens__ = None;
                let mut total_tokens__ = None;
                let mut cached_input_tokens__ = None;
                let mut reasoning_tokens__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::InputTokens => {
                            if input_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("inputTokens"));
                            }
                            input_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::OutputTokens => {
                            if output_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("outputTokens"));
                            }
                            output_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::TotalTokens => {
                            if total_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totalTokens"));
                            }
                            total_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::CachedInputTokens => {
                            if cached_input_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cachedInputTokens"));
                            }
                            cached_input_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::ReasoningTokens => {
                            if reasoning_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reasoningTokens"));
                            }
                            reasoning_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TokenCounts {
                    input_tokens: input_tokens__,
                    output_tokens: output_tokens__,
                    total_tokens: total_tokens__,
                    cached_input_tokens: cached_input_tokens__,
                    reasoning_tokens: reasoning_tokens__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.TokenCounts", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TurnFinished {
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
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.agent_name.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.harness.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.session_id.is_empty() {
            len += 1;
        }
        if !self.turn_id.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if self.duration.is_some() {
            len += 1;
        }
        if self.tokens.is_some() {
            len += 1;
        }
        if self.usage.is_some() {
            len += 1;
        }
        if self.finished_at.is_some() {
            len += 1;
        }
        if !self.labels.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if !self.harness_version.is_empty() {
            len += 1;
        }
        if !self.adjutant_version.is_empty() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if self.started_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.TurnFinished", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.harness.is_empty() {
            struct_ser.serialize_field("harness", &self.harness)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.session_id.is_empty() {
            struct_ser.serialize_field("session_id", &self.session_id)?;
        }
        if !self.turn_id.is_empty() {
            struct_ser.serialize_field("turn_id", &self.turn_id)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if let Some(v) = self.duration.as_ref() {
            struct_ser.serialize_field("duration", v)?;
        }
        if let Some(v) = self.tokens.as_ref() {
            struct_ser.serialize_field("tokens", v)?;
        }
        if let Some(v) = self.usage.as_ref() {
            struct_ser.serialize_field("usage", v)?;
        }
        if let Some(v) = self.finished_at.as_ref() {
            struct_ser.serialize_field("finished_at", v)?;
        }
        if !self.labels.is_empty() {
            struct_ser.serialize_field("labels", &self.labels)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if !self.harness_version.is_empty() {
            struct_ser.serialize_field("harness_version", &self.harness_version)?;
        }
        if !self.adjutant_version.is_empty() {
            struct_ser.serialize_field("adjutant_version", &self.adjutant_version)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if let Some(v) = self.started_at.as_ref() {
            struct_ser.serialize_field("started_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TurnFinished {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "agent_id",
            "agentId",
            "agent_name",
            "agentName",
            "runtime",
            "harness",
            "provider",
            "account",
            "model",
            "session_id",
            "sessionId",
            "turn_id",
            "turnId",
            "status",
            "duration",
            "tokens",
            "usage",
            "finished_at",
            "finishedAt",
            "labels",
            "metadata",
            "harness_version",
            "harnessVersion",
            "adjutant_version",
            "adjutantVersion",
            "error",
            "started_at",
            "startedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            AgentId,
            AgentName,
            Runtime,
            Harness,
            Provider,
            Account,
            Model,
            SessionId,
            TurnId,
            Status,
            Duration,
            Tokens,
            Usage,
            FinishedAt,
            Labels,
            Metadata,
            HarnessVersion,
            AdjutantVersion,
            Error,
            StartedAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "harness" => Ok(GeneratedField::Harness),
                            "provider" => Ok(GeneratedField::Provider),
                            "account" => Ok(GeneratedField::Account),
                            "model" => Ok(GeneratedField::Model),
                            "sessionId" | "session_id" => Ok(GeneratedField::SessionId),
                            "turnId" | "turn_id" => Ok(GeneratedField::TurnId),
                            "status" => Ok(GeneratedField::Status),
                            "duration" => Ok(GeneratedField::Duration),
                            "tokens" => Ok(GeneratedField::Tokens),
                            "usage" => Ok(GeneratedField::Usage),
                            "finishedAt" | "finished_at" => Ok(GeneratedField::FinishedAt),
                            "labels" => Ok(GeneratedField::Labels),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "harnessVersion" | "harness_version" => Ok(GeneratedField::HarnessVersion),
                            "adjutantVersion" | "adjutant_version" => Ok(GeneratedField::AdjutantVersion),
                            "error" => Ok(GeneratedField::Error),
                            "startedAt" | "started_at" => Ok(GeneratedField::StartedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TurnFinished;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.TurnFinished")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TurnFinished, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut runtime__ = None;
                let mut harness__ = None;
                let mut provider__ = None;
                let mut account__ = None;
                let mut model__ = None;
                let mut session_id__ = None;
                let mut turn_id__ = None;
                let mut status__ = None;
                let mut duration__ = None;
                let mut tokens__ = None;
                let mut usage__ = None;
                let mut finished_at__ = None;
                let mut labels__ = None;
                let mut metadata__ = None;
                let mut harness_version__ = None;
                let mut adjutant_version__ = None;
                let mut error__ = None;
                let mut started_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentName => {
                            if agent_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentName"));
                            }
                            agent_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Harness => {
                            if harness__.is_some() {
                                return Err(serde::de::Error::duplicate_field("harness"));
                            }
                            harness__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SessionId => {
                            if session_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sessionId"));
                            }
                            session_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TurnId => {
                            if turn_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("turnId"));
                            }
                            turn_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Duration => {
                            if duration__.is_some() {
                                return Err(serde::de::Error::duplicate_field("duration"));
                            }
                            duration__ = map_.next_value()?;
                        }
                        GeneratedField::Tokens => {
                            if tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tokens"));
                            }
                            tokens__ = map_.next_value()?;
                        }
                        GeneratedField::Usage => {
                            if usage__.is_some() {
                                return Err(serde::de::Error::duplicate_field("usage"));
                            }
                            usage__ = map_.next_value()?;
                        }
                        GeneratedField::FinishedAt => {
                            if finished_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("finishedAt"));
                            }
                            finished_at__ = map_.next_value()?;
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
                        GeneratedField::HarnessVersion => {
                            if harness_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("harnessVersion"));
                            }
                            harness_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AdjutantVersion => {
                            if adjutant_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("adjutantVersion"));
                            }
                            adjutant_version__ = Some(map_.next_value()?);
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
                            started_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TurnFinished {
                    meta: meta__,
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    harness: harness__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    session_id: session_id__.unwrap_or_default(),
                    turn_id: turn_id__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    duration: duration__,
                    tokens: tokens__,
                    usage: usage__,
                    finished_at: finished_at__,
                    labels: labels__.unwrap_or_default(),
                    metadata: metadata__,
                    harness_version: harness_version__.unwrap_or_default(),
                    adjutant_version: adjutant_version__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    started_at: started_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.TurnFinished", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebSearchError {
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
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WebSearchError", len)?;
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebSearchError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "message",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            Message,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebSearchError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WebSearchError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebSearchError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut message__ = None;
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebSearchError {
                    code: code__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WebSearchError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebSearchProvider {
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
        if self.default.is_some() {
            len += 1;
        }
        if self.ready.is_some() {
            len += 1;
        }
        if self.error.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WebSearchProvider", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.default.as_ref() {
            struct_ser.serialize_field("default", v)?;
        }
        if let Some(v) = self.ready.as_ref() {
            struct_ser.serialize_field("ready", v)?;
        }
        if let Some(v) = self.error.as_ref() {
            struct_ser.serialize_field("error", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebSearchProvider {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "default",
            "ready",
            "error",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Default,
            Ready,
            Error,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "ready" => Ok(GeneratedField::Ready),
                            "error" => Ok(GeneratedField::Error),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebSearchProvider;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WebSearchProvider")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebSearchProvider, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut default__ = None;
                let mut ready__ = None;
                let mut error__ = None;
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
                            default__ = map_.next_value()?;
                        }
                        GeneratedField::Ready => {
                            if ready__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ready"));
                            }
                            ready__ = map_.next_value()?;
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebSearchProvider {
                    name: name__.unwrap_or_default(),
                    default: default__,
                    ready: ready__,
                    error: error__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WebSearchProvider", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebSearchProviders {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.providers.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WebSearchProviders", len)?;
        if !self.providers.is_empty() {
            struct_ser.serialize_field("providers", &self.providers)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebSearchProviders {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "providers",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Providers,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "providers" => Ok(GeneratedField::Providers),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebSearchProviders;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WebSearchProviders")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebSearchProviders, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut providers__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Providers => {
                            if providers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("providers"));
                            }
                            providers__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebSearchProviders {
                    providers: providers__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WebSearchProviders", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebSearchResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.query.is_some() {
            len += 1;
        }
        if self.provider.is_some() {
            len += 1;
        }
        if !self.results.is_empty() {
            len += 1;
        }
        if self.error.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WebSearchResponse", len)?;
        if let Some(v) = self.query.as_ref() {
            struct_ser.serialize_field("query", v)?;
        }
        if let Some(v) = self.provider.as_ref() {
            struct_ser.serialize_field("provider", v)?;
        }
        if !self.results.is_empty() {
            struct_ser.serialize_field("results", &self.results)?;
        }
        if let Some(v) = self.error.as_ref() {
            struct_ser.serialize_field("error", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebSearchResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "query",
            "provider",
            "results",
            "error",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Query,
            Provider,
            Results,
            Error,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "query" => Ok(GeneratedField::Query),
                            "provider" => Ok(GeneratedField::Provider),
                            "results" => Ok(GeneratedField::Results),
                            "error" => Ok(GeneratedField::Error),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebSearchResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WebSearchResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebSearchResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut query__ = None;
                let mut provider__ = None;
                let mut results__ = None;
                let mut error__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Query => {
                            if query__.is_some() {
                                return Err(serde::de::Error::duplicate_field("query"));
                            }
                            query__ = map_.next_value()?;
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = map_.next_value()?;
                        }
                        GeneratedField::Results => {
                            if results__.is_some() {
                                return Err(serde::de::Error::duplicate_field("results"));
                            }
                            results__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebSearchResponse {
                    query: query__,
                    provider: provider__,
                    results: results__.unwrap_or_default(),
                    error: error__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WebSearchResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebSearchResult {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.rank != 0 {
            len += 1;
        }
        if self.title.is_some() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.snippet.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WebSearchResult", len)?;
        if self.rank != 0 {
            struct_ser.serialize_field("rank", &self.rank)?;
        }
        if let Some(v) = self.title.as_ref() {
            struct_ser.serialize_field("title", v)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.snippet.is_empty() {
            struct_ser.serialize_field("snippet", &self.snippet)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebSearchResult {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "rank",
            "title",
            "url",
            "snippet",
            "provider",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Rank,
            Title,
            Url,
            Snippet,
            Provider,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "rank" => Ok(GeneratedField::Rank),
                            "title" => Ok(GeneratedField::Title),
                            "url" => Ok(GeneratedField::Url),
                            "snippet" => Ok(GeneratedField::Snippet),
                            "provider" => Ok(GeneratedField::Provider),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WebSearchResult;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WebSearchResult")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebSearchResult, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut rank__ = None;
                let mut title__ = None;
                let mut url__ = None;
                let mut snippet__ = None;
                let mut provider__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Rank => {
                            if rank__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rank"));
                            }
                            rank__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = map_.next_value()?;
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Snippet => {
                            if snippet__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snippet"));
                            }
                            snippet__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WebSearchResult {
                    rank: rank__.unwrap_or_default(),
                    title: title__,
                    url: url__.unwrap_or_default(),
                    snippet: snippet__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WebSearchResult", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceAssistantText {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.text.is_empty() {
            len += 1;
        }
        if self.markers.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceAssistantText", len)?;
        if !self.text.is_empty() {
            struct_ser.serialize_field("text", &self.text)?;
        }
        if let Some(v) = self.markers.as_ref() {
            struct_ser.serialize_field("markers", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceAssistantText {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "text",
            "markers",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Text,
            Markers,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "text" => Ok(GeneratedField::Text),
                            "markers" => Ok(GeneratedField::Markers),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceAssistantText;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceAssistantText")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceAssistantText, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut text__ = None;
                let mut markers__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Text => {
                            if text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("text"));
                            }
                            text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Markers => {
                            if markers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("markers"));
                            }
                            markers__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceAssistantText {
                    text: text__.unwrap_or_default(),
                    markers: markers__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceAssistantText", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceConfig {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.enabled {
            len += 1;
        }
        if !self.attempt_id.is_empty() {
            len += 1;
        }
        if self.max_bytes != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceConfig", len)?;
        if self.enabled {
            struct_ser.serialize_field("enabled", &self.enabled)?;
        }
        if !self.attempt_id.is_empty() {
            struct_ser.serialize_field("attempt_id", &self.attempt_id)?;
        }
        if self.max_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("max_bytes", ToString::to_string(&self.max_bytes).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceConfig {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "enabled",
            "attempt_id",
            "attemptId",
            "max_bytes",
            "maxBytes",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Enabled,
            AttemptId,
            MaxBytes,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "enabled" => Ok(GeneratedField::Enabled),
                            "attemptId" | "attempt_id" => Ok(GeneratedField::AttemptId),
                            "maxBytes" | "max_bytes" => Ok(GeneratedField::MaxBytes),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceConfig;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceConfig")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceConfig, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut enabled__ = None;
                let mut attempt_id__ = None;
                let mut max_bytes__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Enabled => {
                            if enabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enabled"));
                            }
                            enabled__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AttemptId => {
                            if attempt_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attemptId"));
                            }
                            attempt_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MaxBytes => {
                            if max_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxBytes"));
                            }
                            max_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceConfig {
                    enabled: enabled__.unwrap_or_default(),
                    attempt_id: attempt_id__.unwrap_or_default(),
                    max_bytes: max_bytes__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceConfig", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceEnd {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.status != 0 {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceEnd", len)?;
        if self.status != 0 {
            let v = WorkerTraceEndStatus::try_from(self.status)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.status)))?;
            struct_ser.serialize_field("status", &v)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceEnd {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "status",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Status,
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
                            "status" => Ok(GeneratedField::Status),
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
            type Value = WorkerTraceEnd;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceEnd")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceEnd, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut status__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value::<WorkerTraceEndStatus>()? as i32);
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
                Ok(WorkerTraceEnd {
                    status: status__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceEnd", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceEndStatus {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "WORKER_TRACE_END_STATUS_UNSPECIFIED",
            Self::Complete => "WORKER_TRACE_END_STATUS_COMPLETE",
            Self::Partial => "WORKER_TRACE_END_STATUS_PARTIAL",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceEndStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "WORKER_TRACE_END_STATUS_UNSPECIFIED",
            "WORKER_TRACE_END_STATUS_COMPLETE",
            "WORKER_TRACE_END_STATUS_PARTIAL",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceEndStatus;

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
                    "WORKER_TRACE_END_STATUS_UNSPECIFIED" => Ok(WorkerTraceEndStatus::Unspecified),
                    "WORKER_TRACE_END_STATUS_COMPLETE" => Ok(WorkerTraceEndStatus::Complete),
                    "WORKER_TRACE_END_STATUS_PARTIAL" => Ok(WorkerTraceEndStatus::Partial),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceEvent {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.version != 0 {
            len += 1;
        }
        if !self.attempt_id.is_empty() {
            len += 1;
        }
        if self.seq != 0 {
            len += 1;
        }
        if self.body.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceEvent", len)?;
        if self.version != 0 {
            struct_ser.serialize_field("version", &self.version)?;
        }
        if !self.attempt_id.is_empty() {
            struct_ser.serialize_field("attempt_id", &self.attempt_id)?;
        }
        if self.seq != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("seq", ToString::to_string(&self.seq).as_str())?;
        }
        if let Some(v) = self.body.as_ref() {
            match v {
                worker_trace_event::Body::Start(v) => {
                    struct_ser.serialize_field("start", v)?;
                }
                worker_trace_event::Body::AssistantText(v) => {
                    struct_ser.serialize_field("assistant_text", v)?;
                }
                worker_trace_event::Body::ToolCall(v) => {
                    struct_ser.serialize_field("tool_call", v)?;
                }
                worker_trace_event::Body::ToolResult(v) => {
                    struct_ser.serialize_field("tool_result", v)?;
                }
                worker_trace_event::Body::FinalAnswer(v) => {
                    struct_ser.serialize_field("final_answer", v)?;
                }
                worker_trace_event::Body::End(v) => {
                    struct_ser.serialize_field("end", v)?;
                }
            }
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceEvent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "version",
            "attempt_id",
            "attemptId",
            "seq",
            "start",
            "assistant_text",
            "assistantText",
            "tool_call",
            "toolCall",
            "tool_result",
            "toolResult",
            "final_answer",
            "finalAnswer",
            "end",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Version,
            AttemptId,
            Seq,
            Start,
            AssistantText,
            ToolCall,
            ToolResult,
            FinalAnswer,
            End,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "version" => Ok(GeneratedField::Version),
                            "attemptId" | "attempt_id" => Ok(GeneratedField::AttemptId),
                            "seq" => Ok(GeneratedField::Seq),
                            "start" => Ok(GeneratedField::Start),
                            "assistantText" | "assistant_text" => Ok(GeneratedField::AssistantText),
                            "toolCall" | "tool_call" => Ok(GeneratedField::ToolCall),
                            "toolResult" | "tool_result" => Ok(GeneratedField::ToolResult),
                            "finalAnswer" | "final_answer" => Ok(GeneratedField::FinalAnswer),
                            "end" => Ok(GeneratedField::End),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceEvent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceEvent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceEvent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut version__ = None;
                let mut attempt_id__ = None;
                let mut seq__ = None;
                let mut body__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Version => {
                            if version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("version"));
                            }
                            version__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::AttemptId => {
                            if attempt_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attemptId"));
                            }
                            attempt_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Seq => {
                            if seq__.is_some() {
                                return Err(serde::de::Error::duplicate_field("seq"));
                            }
                            seq__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Start => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("start"));
                            }
                            body__ = map_.next_value::<::std::option::Option<_>>()?.map(worker_trace_event::Body::Start)
;
                        }
                        GeneratedField::AssistantText => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("assistantText"));
                            }
                            body__ = map_.next_value::<::std::option::Option<_>>()?.map(worker_trace_event::Body::AssistantText)
;
                        }
                        GeneratedField::ToolCall => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolCall"));
                            }
                            body__ = map_.next_value::<::std::option::Option<_>>()?.map(worker_trace_event::Body::ToolCall)
;
                        }
                        GeneratedField::ToolResult => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolResult"));
                            }
                            body__ = map_.next_value::<::std::option::Option<_>>()?.map(worker_trace_event::Body::ToolResult)
;
                        }
                        GeneratedField::FinalAnswer => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("finalAnswer"));
                            }
                            body__ = map_.next_value::<::std::option::Option<_>>()?.map(worker_trace_event::Body::FinalAnswer)
;
                        }
                        GeneratedField::End => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("end"));
                            }
                            body__ = map_.next_value::<::std::option::Option<_>>()?.map(worker_trace_event::Body::End)
;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceEvent {
                    version: version__.unwrap_or_default(),
                    attempt_id: attempt_id__.unwrap_or_default(),
                    seq: seq__.unwrap_or_default(),
                    body: body__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceEvent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceFinalAnswer {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.text.is_empty() {
            len += 1;
        }
        if self.markers.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceFinalAnswer", len)?;
        if !self.text.is_empty() {
            struct_ser.serialize_field("text", &self.text)?;
        }
        if let Some(v) = self.markers.as_ref() {
            struct_ser.serialize_field("markers", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceFinalAnswer {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "text",
            "markers",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Text,
            Markers,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "text" => Ok(GeneratedField::Text),
                            "markers" => Ok(GeneratedField::Markers),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceFinalAnswer;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceFinalAnswer")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceFinalAnswer, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut text__ = None;
                let mut markers__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Text => {
                            if text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("text"));
                            }
                            text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Markers => {
                            if markers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("markers"));
                            }
                            markers__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceFinalAnswer {
                    text: text__.unwrap_or_default(),
                    markers: markers__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceFinalAnswer", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceMarkers {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.redacted {
            len += 1;
        }
        if self.truncated {
            len += 1;
        }
        if self.original_bytes != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceMarkers", len)?;
        if self.redacted {
            struct_ser.serialize_field("redacted", &self.redacted)?;
        }
        if self.truncated {
            struct_ser.serialize_field("truncated", &self.truncated)?;
        }
        if self.original_bytes != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("original_bytes", ToString::to_string(&self.original_bytes).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceMarkers {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "redacted",
            "truncated",
            "original_bytes",
            "originalBytes",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Redacted,
            Truncated,
            OriginalBytes,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "redacted" => Ok(GeneratedField::Redacted),
                            "truncated" => Ok(GeneratedField::Truncated),
                            "originalBytes" | "original_bytes" => Ok(GeneratedField::OriginalBytes),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceMarkers;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceMarkers")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceMarkers, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut redacted__ = None;
                let mut truncated__ = None;
                let mut original_bytes__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Redacted => {
                            if redacted__.is_some() {
                                return Err(serde::de::Error::duplicate_field("redacted"));
                            }
                            redacted__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Truncated => {
                            if truncated__.is_some() {
                                return Err(serde::de::Error::duplicate_field("truncated"));
                            }
                            truncated__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OriginalBytes => {
                            if original_bytes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("originalBytes"));
                            }
                            original_bytes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceMarkers {
                    redacted: redacted__.unwrap_or_default(),
                    truncated: truncated__.unwrap_or_default(),
                    original_bytes: original_bytes__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceMarkers", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceStart {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.runner.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.task.is_empty() {
            len += 1;
        }
        if !self.tool_schemas.is_empty() {
            len += 1;
        }
        if self.task_markers.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceStart", len)?;
        if !self.runner.is_empty() {
            struct_ser.serialize_field("runner", &self.runner)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.task.is_empty() {
            struct_ser.serialize_field("task", &self.task)?;
        }
        if !self.tool_schemas.is_empty() {
            struct_ser.serialize_field("tool_schemas", &self.tool_schemas)?;
        }
        if let Some(v) = self.task_markers.as_ref() {
            struct_ser.serialize_field("task_markers", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceStart {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "runner",
            "provider",
            "model",
            "task",
            "tool_schemas",
            "toolSchemas",
            "task_markers",
            "taskMarkers",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Runner,
            Provider,
            Model,
            Task,
            ToolSchemas,
            TaskMarkers,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "runner" => Ok(GeneratedField::Runner),
                            "provider" => Ok(GeneratedField::Provider),
                            "model" => Ok(GeneratedField::Model),
                            "task" => Ok(GeneratedField::Task),
                            "toolSchemas" | "tool_schemas" => Ok(GeneratedField::ToolSchemas),
                            "taskMarkers" | "task_markers" => Ok(GeneratedField::TaskMarkers),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceStart;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceStart")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceStart, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut runner__ = None;
                let mut provider__ = None;
                let mut model__ = None;
                let mut task__ = None;
                let mut tool_schemas__ = None;
                let mut task_markers__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Runner => {
                            if runner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runner"));
                            }
                            runner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Task => {
                            if task__.is_some() {
                                return Err(serde::de::Error::duplicate_field("task"));
                            }
                            task__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToolSchemas => {
                            if tool_schemas__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolSchemas"));
                            }
                            tool_schemas__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TaskMarkers => {
                            if task_markers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("taskMarkers"));
                            }
                            task_markers__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceStart {
                    runner: runner__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    task: task__.unwrap_or_default(),
                    tool_schemas: tool_schemas__.unwrap_or_default(),
                    task_markers: task_markers__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceStart", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceToolCall {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.call_id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if self.arguments.is_some() {
            len += 1;
        }
        if self.markers.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceToolCall", len)?;
        if !self.call_id.is_empty() {
            struct_ser.serialize_field("call_id", &self.call_id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.arguments.as_ref() {
            struct_ser.serialize_field("arguments", v)?;
        }
        if let Some(v) = self.markers.as_ref() {
            struct_ser.serialize_field("markers", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceToolCall {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "call_id",
            "callId",
            "name",
            "arguments",
            "markers",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CallId,
            Name,
            Arguments,
            Markers,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "callId" | "call_id" => Ok(GeneratedField::CallId),
                            "name" => Ok(GeneratedField::Name),
                            "arguments" => Ok(GeneratedField::Arguments),
                            "markers" => Ok(GeneratedField::Markers),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceToolCall;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceToolCall")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceToolCall, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut call_id__ = None;
                let mut name__ = None;
                let mut arguments__ = None;
                let mut markers__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CallId => {
                            if call_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("callId"));
                            }
                            call_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Arguments => {
                            if arguments__.is_some() {
                                return Err(serde::de::Error::duplicate_field("arguments"));
                            }
                            arguments__ = map_.next_value()?;
                        }
                        GeneratedField::Markers => {
                            if markers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("markers"));
                            }
                            markers__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceToolCall {
                    call_id: call_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    arguments: arguments__,
                    markers: markers__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceToolCall", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceToolResult {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.call_id.is_empty() {
            len += 1;
        }
        if !self.text.is_empty() {
            len += 1;
        }
        if self.error {
            len += 1;
        }
        if self.exit_code.is_some() {
            len += 1;
        }
        if self.markers.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceToolResult", len)?;
        if !self.call_id.is_empty() {
            struct_ser.serialize_field("call_id", &self.call_id)?;
        }
        if !self.text.is_empty() {
            struct_ser.serialize_field("text", &self.text)?;
        }
        if self.error {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if let Some(v) = self.exit_code.as_ref() {
            struct_ser.serialize_field("exit_code", v)?;
        }
        if let Some(v) = self.markers.as_ref() {
            struct_ser.serialize_field("markers", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceToolResult {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "call_id",
            "callId",
            "text",
            "error",
            "exit_code",
            "exitCode",
            "markers",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            CallId,
            Text,
            Error,
            ExitCode,
            Markers,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "callId" | "call_id" => Ok(GeneratedField::CallId),
                            "text" => Ok(GeneratedField::Text),
                            "error" => Ok(GeneratedField::Error),
                            "exitCode" | "exit_code" => Ok(GeneratedField::ExitCode),
                            "markers" => Ok(GeneratedField::Markers),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceToolResult;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceToolResult")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceToolResult, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut call_id__ = None;
                let mut text__ = None;
                let mut error__ = None;
                let mut exit_code__ = None;
                let mut markers__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::CallId => {
                            if call_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("callId"));
                            }
                            call_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Text => {
                            if text__.is_some() {
                                return Err(serde::de::Error::duplicate_field("text"));
                            }
                            text__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExitCode => {
                            if exit_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("exitCode"));
                            }
                            exit_code__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Markers => {
                            if markers__.is_some() {
                                return Err(serde::de::Error::duplicate_field("markers"));
                            }
                            markers__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceToolResult {
                    call_id: call_id__.unwrap_or_default(),
                    text: text__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    exit_code: exit_code__,
                    markers: markers__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceToolResult", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerTraceToolSchema {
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
        if !self.description.is_empty() {
            len += 1;
        }
        if self.parameters.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.adjutant.v1.WorkerTraceToolSchema", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if let Some(v) = self.parameters.as_ref() {
            struct_ser.serialize_field("parameters", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerTraceToolSchema {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "description",
            "parameters",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Description,
            Parameters,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "description" => Ok(GeneratedField::Description),
                            "parameters" => Ok(GeneratedField::Parameters),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkerTraceToolSchema;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.adjutant.v1.WorkerTraceToolSchema")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerTraceToolSchema, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut description__ = None;
                let mut parameters__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Parameters => {
                            if parameters__.is_some() {
                                return Err(serde::de::Error::duplicate_field("parameters"));
                            }
                            parameters__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkerTraceToolSchema {
                    name: name__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    parameters: parameters__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.adjutant.v1.WorkerTraceToolSchema", FIELDS, GeneratedVisitor)
    }
}
