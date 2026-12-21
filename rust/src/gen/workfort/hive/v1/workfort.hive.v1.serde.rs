// @generated
impl serde::Serialize for AgentDeleted {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        if !self.nexus_vm_id.is_empty() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentDeleted", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if !self.nexus_vm_id.is_empty() {
            struct_ser.serialize_field("nexus_vm_id", &self.nexus_vm_id)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentDeleted {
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
            "team_id",
            "teamId",
            "project",
            "nexus_vm_id",
            "nexusVmId",
            "actor",
            "occurred_at",
            "occurredAt",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            AgentId,
            AgentName,
            TeamId,
            Project,
            NexusVmId,
            Actor,
            OccurredAt,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "project" => Ok(GeneratedField::Project),
                            "nexusVmId" | "nexus_vm_id" => Ok(GeneratedField::NexusVmId),
                            "actor" => Ok(GeneratedField::Actor),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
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
            type Value = AgentDeleted;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentDeleted")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentDeleted, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut team_id__ = None;
                let mut project__ = None;
                let mut nexus_vm_id__ = None;
                let mut actor__ = None;
                let mut occurred_at__ = None;
                let mut metadata__ = None;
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
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NexusVmId => {
                            if nexus_vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nexusVmId"));
                            }
                            nexus_vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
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
                Ok(AgentDeleted {
                    meta: meta__,
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                    nexus_vm_id: nexus_vm_id__.unwrap_or_default(),
                    actor: actor__,
                    occurred_at: occurred_at__,
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentDeleted", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentDisabled {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        if !self.nexus_vm_id.is_empty() {
            len += 1;
        }
        if !self.step.is_empty() {
            len += 1;
        }
        if self.now {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentDisabled", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if !self.nexus_vm_id.is_empty() {
            struct_ser.serialize_field("nexus_vm_id", &self.nexus_vm_id)?;
        }
        if !self.step.is_empty() {
            struct_ser.serialize_field("step", &self.step)?;
        }
        if self.now {
            struct_ser.serialize_field("now", &self.now)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentDisabled {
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
            "team_id",
            "teamId",
            "project",
            "nexus_vm_id",
            "nexusVmId",
            "step",
            "now",
            "actor",
            "reason",
            "occurred_at",
            "occurredAt",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            AgentId,
            AgentName,
            TeamId,
            Project,
            NexusVmId,
            Step,
            Now,
            Actor,
            Reason,
            OccurredAt,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "project" => Ok(GeneratedField::Project),
                            "nexusVmId" | "nexus_vm_id" => Ok(GeneratedField::NexusVmId),
                            "step" => Ok(GeneratedField::Step),
                            "now" => Ok(GeneratedField::Now),
                            "actor" => Ok(GeneratedField::Actor),
                            "reason" => Ok(GeneratedField::Reason),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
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
            type Value = AgentDisabled;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentDisabled")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentDisabled, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut team_id__ = None;
                let mut project__ = None;
                let mut nexus_vm_id__ = None;
                let mut step__ = None;
                let mut now__ = None;
                let mut actor__ = None;
                let mut reason__ = None;
                let mut occurred_at__ = None;
                let mut metadata__ = None;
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
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NexusVmId => {
                            if nexus_vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nexusVmId"));
                            }
                            nexus_vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Step => {
                            if step__.is_some() {
                                return Err(serde::de::Error::duplicate_field("step"));
                            }
                            step__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Now => {
                            if now__.is_some() {
                                return Err(serde::de::Error::duplicate_field("now"));
                            }
                            now__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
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
                Ok(AgentDisabled {
                    meta: meta__,
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                    nexus_vm_id: nexus_vm_id__.unwrap_or_default(),
                    step: step__.unwrap_or_default(),
                    now: now__.unwrap_or_default(),
                    actor: actor__,
                    reason: reason__.unwrap_or_default(),
                    occurred_at: occurred_at__,
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentDisabled", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentProvisioningChanged {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        if !self.changed_sections.is_empty() {
            len += 1;
        }
        if self.profile_revision != 0 {
            len += 1;
        }
        if self.restart_requested_revision != 0 {
            len += 1;
        }
        if self.restart_requested {
            len += 1;
        }
        if self.profile.is_some() {
            len += 1;
        }
        if self.tool_set.is_some() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentProvisioningChanged", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if !self.changed_sections.is_empty() {
            struct_ser.serialize_field("changed_sections", &self.changed_sections)?;
        }
        if self.profile_revision != 0 {
            struct_ser.serialize_field("profile_revision", &self.profile_revision)?;
        }
        if self.restart_requested_revision != 0 {
            struct_ser.serialize_field("restart_requested_revision", &self.restart_requested_revision)?;
        }
        if self.restart_requested {
            struct_ser.serialize_field("restart_requested", &self.restart_requested)?;
        }
        if let Some(v) = self.profile.as_ref() {
            struct_ser.serialize_field("profile", v)?;
        }
        if let Some(v) = self.tool_set.as_ref() {
            struct_ser.serialize_field("tool_set", v)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentProvisioningChanged {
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
            "team_id",
            "teamId",
            "project",
            "changed_sections",
            "changedSections",
            "profile_revision",
            "profileRevision",
            "restart_requested_revision",
            "restartRequestedRevision",
            "restart_requested",
            "restartRequested",
            "profile",
            "tool_set",
            "toolSet",
            "actor",
            "occurred_at",
            "occurredAt",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            AgentId,
            AgentName,
            TeamId,
            Project,
            ChangedSections,
            ProfileRevision,
            RestartRequestedRevision,
            RestartRequested,
            Profile,
            ToolSet,
            Actor,
            OccurredAt,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "project" => Ok(GeneratedField::Project),
                            "changedSections" | "changed_sections" => Ok(GeneratedField::ChangedSections),
                            "profileRevision" | "profile_revision" => Ok(GeneratedField::ProfileRevision),
                            "restartRequestedRevision" | "restart_requested_revision" => Ok(GeneratedField::RestartRequestedRevision),
                            "restartRequested" | "restart_requested" => Ok(GeneratedField::RestartRequested),
                            "profile" => Ok(GeneratedField::Profile),
                            "toolSet" | "tool_set" => Ok(GeneratedField::ToolSet),
                            "actor" => Ok(GeneratedField::Actor),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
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
            type Value = AgentProvisioningChanged;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentProvisioningChanged")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentProvisioningChanged, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut team_id__ = None;
                let mut project__ = None;
                let mut changed_sections__ = None;
                let mut profile_revision__ = None;
                let mut restart_requested_revision__ = None;
                let mut restart_requested__ = None;
                let mut profile__ = None;
                let mut tool_set__ = None;
                let mut actor__ = None;
                let mut occurred_at__ = None;
                let mut metadata__ = None;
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
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChangedSections => {
                            if changed_sections__.is_some() {
                                return Err(serde::de::Error::duplicate_field("changedSections"));
                            }
                            changed_sections__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProfileRevision => {
                            if profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profileRevision"));
                            }
                            profile_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RestartRequestedRevision => {
                            if restart_requested_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartRequestedRevision"));
                            }
                            restart_requested_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RestartRequested => {
                            if restart_requested__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartRequested"));
                            }
                            restart_requested__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Profile => {
                            if profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profile"));
                            }
                            profile__ = map_.next_value()?;
                        }
                        GeneratedField::ToolSet => {
                            if tool_set__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolSet"));
                            }
                            tool_set__ = map_.next_value()?;
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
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
                Ok(AgentProvisioningChanged {
                    meta: meta__,
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                    changed_sections: changed_sections__.unwrap_or_default(),
                    profile_revision: profile_revision__.unwrap_or_default(),
                    restart_requested_revision: restart_requested_revision__.unwrap_or_default(),
                    restart_requested: restart_requested__.unwrap_or_default(),
                    profile: profile__,
                    tool_set: tool_set__,
                    actor: actor__,
                    occurred_at: occurred_at__,
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentProvisioningChanged", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MemoryRef {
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
        if !self.scope.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.owner_id.is_empty() {
            len += 1;
        }
        if !self.author_id.is_empty() {
            len += 1;
        }
        if !self.updated_by.is_empty() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.MemoryRef", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.scope.is_empty() {
            struct_ser.serialize_field("scope", &self.scope)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.owner_id.is_empty() {
            struct_ser.serialize_field("owner_id", &self.owner_id)?;
        }
        if !self.author_id.is_empty() {
            struct_ser.serialize_field("author_id", &self.author_id)?;
        }
        if !self.updated_by.is_empty() {
            struct_ser.serialize_field("updated_by", &self.updated_by)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MemoryRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "scope",
            "title",
            "owner_id",
            "ownerId",
            "author_id",
            "authorId",
            "updated_by",
            "updatedBy",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Scope,
            Title,
            OwnerId,
            AuthorId,
            UpdatedBy,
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
                            "scope" => Ok(GeneratedField::Scope),
                            "title" => Ok(GeneratedField::Title),
                            "ownerId" | "owner_id" => Ok(GeneratedField::OwnerId),
                            "authorId" | "author_id" => Ok(GeneratedField::AuthorId),
                            "updatedBy" | "updated_by" => Ok(GeneratedField::UpdatedBy),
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
            type Value = MemoryRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.MemoryRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MemoryRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut scope__ = None;
                let mut title__ = None;
                let mut owner_id__ = None;
                let mut author_id__ = None;
                let mut updated_by__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Scope => {
                            if scope__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scope"));
                            }
                            scope__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OwnerId => {
                            if owner_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ownerId"));
                            }
                            owner_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AuthorId => {
                            if author_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("authorId"));
                            }
                            author_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdatedBy => {
                            if updated_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedBy"));
                            }
                            updated_by__ = Some(map_.next_value()?);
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
                Ok(MemoryRef {
                    id: id__.unwrap_or_default(),
                    scope: scope__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    owner_id: owner_id__.unwrap_or_default(),
                    author_id: author_id__.unwrap_or_default(),
                    updated_by: updated_by__.unwrap_or_default(),
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.MemoryRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MemoryUpdated {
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
        if self.memory.is_some() {
            len += 1;
        }
        if !self.action.is_empty() {
            len += 1;
        }
        if !self.document_kind.is_empty() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if self.occurred_at.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.MemoryUpdated", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if let Some(v) = self.memory.as_ref() {
            struct_ser.serialize_field("memory", v)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if !self.document_kind.is_empty() {
            struct_ser.serialize_field("document_kind", &self.document_kind)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if let Some(v) = self.occurred_at.as_ref() {
            struct_ser.serialize_field("occurred_at", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MemoryUpdated {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "memory",
            "action",
            "document_kind",
            "documentKind",
            "actor",
            "occurred_at",
            "occurredAt",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            Memory,
            Action,
            DocumentKind,
            Actor,
            OccurredAt,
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
                            "memory" => Ok(GeneratedField::Memory),
                            "action" => Ok(GeneratedField::Action),
                            "documentKind" | "document_kind" => Ok(GeneratedField::DocumentKind),
                            "actor" => Ok(GeneratedField::Actor),
                            "occurredAt" | "occurred_at" => Ok(GeneratedField::OccurredAt),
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
            type Value = MemoryUpdated;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.MemoryUpdated")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MemoryUpdated, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut memory__ = None;
                let mut action__ = None;
                let mut document_kind__ = None;
                let mut actor__ = None;
                let mut occurred_at__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::Memory => {
                            if memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memory"));
                            }
                            memory__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DocumentKind => {
                            if document_kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("documentKind"));
                            }
                            document_kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::OccurredAt => {
                            if occurred_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("occurredAt"));
                            }
                            occurred_at__ = map_.next_value()?;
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
                Ok(MemoryUpdated {
                    meta: meta__,
                    memory: memory__,
                    action: action__.unwrap_or_default(),
                    document_kind: document_kind__.unwrap_or_default(),
                    actor: actor__,
                    occurred_at: occurred_at__,
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.MemoryUpdated", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProfileRef {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.account_kind.is_empty() {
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
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.preset.is_empty() {
            len += 1;
        }
        if !self.base_url.is_empty() {
            len += 1;
        }
        if !self.credential_ref.is_empty() {
            len += 1;
        }
        if self.profile_revision != 0 {
            len += 1;
        }
        if self.restart_requested_revision != 0 {
            len += 1;
        }
        if self.context_window.is_some() {
            len += 1;
        }
        if self.max_output_tokens.is_some() {
            len += 1;
        }
        if self.settings.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProfileRef", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.account_kind.is_empty() {
            struct_ser.serialize_field("account_kind", &self.account_kind)?;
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
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.preset.is_empty() {
            struct_ser.serialize_field("preset", &self.preset)?;
        }
        if !self.base_url.is_empty() {
            struct_ser.serialize_field("base_url", &self.base_url)?;
        }
        if !self.credential_ref.is_empty() {
            struct_ser.serialize_field("credential_ref", &self.credential_ref)?;
        }
        if self.profile_revision != 0 {
            struct_ser.serialize_field("profile_revision", &self.profile_revision)?;
        }
        if self.restart_requested_revision != 0 {
            struct_ser.serialize_field("restart_requested_revision", &self.restart_requested_revision)?;
        }
        if let Some(v) = self.context_window.as_ref() {
            struct_ser.serialize_field("context_window", v)?;
        }
        if let Some(v) = self.max_output_tokens.as_ref() {
            struct_ser.serialize_field("max_output_tokens", v)?;
        }
        if let Some(v) = self.settings.as_ref() {
            struct_ser.serialize_field("settings", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProfileRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "account_kind",
            "accountKind",
            "runtime",
            "harness",
            "provider",
            "model",
            "preset",
            "base_url",
            "baseUrl",
            "credential_ref",
            "credentialRef",
            "profile_revision",
            "profileRevision",
            "restart_requested_revision",
            "restartRequestedRevision",
            "context_window",
            "contextWindow",
            "max_output_tokens",
            "maxOutputTokens",
            "settings",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            AccountKind,
            Runtime,
            Harness,
            Provider,
            Model,
            Preset,
            BaseUrl,
            CredentialRef,
            ProfileRevision,
            RestartRequestedRevision,
            ContextWindow,
            MaxOutputTokens,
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
                            "account" => Ok(GeneratedField::Account),
                            "accountKind" | "account_kind" => Ok(GeneratedField::AccountKind),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "harness" => Ok(GeneratedField::Harness),
                            "provider" => Ok(GeneratedField::Provider),
                            "model" => Ok(GeneratedField::Model),
                            "preset" => Ok(GeneratedField::Preset),
                            "baseUrl" | "base_url" => Ok(GeneratedField::BaseUrl),
                            "credentialRef" | "credential_ref" => Ok(GeneratedField::CredentialRef),
                            "profileRevision" | "profile_revision" => Ok(GeneratedField::ProfileRevision),
                            "restartRequestedRevision" | "restart_requested_revision" => Ok(GeneratedField::RestartRequestedRevision),
                            "contextWindow" | "context_window" => Ok(GeneratedField::ContextWindow),
                            "maxOutputTokens" | "max_output_tokens" => Ok(GeneratedField::MaxOutputTokens),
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
            type Value = ProfileRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProfileRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProfileRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut account_kind__ = None;
                let mut runtime__ = None;
                let mut harness__ = None;
                let mut provider__ = None;
                let mut model__ = None;
                let mut preset__ = None;
                let mut base_url__ = None;
                let mut credential_ref__ = None;
                let mut profile_revision__ = None;
                let mut restart_requested_revision__ = None;
                let mut context_window__ = None;
                let mut max_output_tokens__ = None;
                let mut settings__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AccountKind => {
                            if account_kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("accountKind"));
                            }
                            account_kind__ = Some(map_.next_value()?);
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
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Preset => {
                            if preset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preset"));
                            }
                            preset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BaseUrl => {
                            if base_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("baseUrl"));
                            }
                            base_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CredentialRef => {
                            if credential_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialRef"));
                            }
                            credential_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProfileRevision => {
                            if profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profileRevision"));
                            }
                            profile_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::RestartRequestedRevision => {
                            if restart_requested_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartRequestedRevision"));
                            }
                            restart_requested_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ContextWindow => {
                            if context_window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contextWindow"));
                            }
                            context_window__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::MaxOutputTokens => {
                            if max_output_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxOutputTokens"));
                            }
                            max_output_tokens__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::Settings => {
                            if settings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("settings"));
                            }
                            settings__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProfileRef {
                    account: account__.unwrap_or_default(),
                    account_kind: account_kind__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    harness: harness__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    preset: preset__.unwrap_or_default(),
                    base_url: base_url__.unwrap_or_default(),
                    credential_ref: credential_ref__.unwrap_or_default(),
                    profile_revision: profile_revision__.unwrap_or_default(),
                    restart_requested_revision: restart_requested_revision__.unwrap_or_default(),
                    context_window: context_window__,
                    max_output_tokens: max_output_tokens__,
                    settings: settings__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProfileRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReplacementStatus {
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
        if !self.replacement_id.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.agent_name.is_empty() {
            len += 1;
        }
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.nexus_vm_id.is_empty() {
            len += 1;
        }
        if self.target_revision != 0 {
            len += 1;
        }
        if !self.target_runtime.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.prev_image.is_empty() {
            len += 1;
        }
        if !self.target_image.is_empty() {
            len += 1;
        }
        if !self.source.is_empty() {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if self.drain_started_at.is_some() {
            len += 1;
        }
        if self.drained_at.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ReplacementStatus", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.replacement_id.is_empty() {
            struct_ser.serialize_field("replacement_id", &self.replacement_id)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.nexus_vm_id.is_empty() {
            struct_ser.serialize_field("nexus_vm_id", &self.nexus_vm_id)?;
        }
        if self.target_revision != 0 {
            struct_ser.serialize_field("target_revision", &self.target_revision)?;
        }
        if !self.target_runtime.is_empty() {
            struct_ser.serialize_field("target_runtime", &self.target_runtime)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.prev_image.is_empty() {
            struct_ser.serialize_field("prev_image", &self.prev_image)?;
        }
        if !self.target_image.is_empty() {
            struct_ser.serialize_field("target_image", &self.target_image)?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if let Some(v) = self.drain_started_at.as_ref() {
            struct_ser.serialize_field("drain_started_at", v)?;
        }
        if let Some(v) = self.drained_at.as_ref() {
            struct_ser.serialize_field("drained_at", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReplacementStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "replacement_id",
            "replacementId",
            "agent_id",
            "agentId",
            "agent_name",
            "agentName",
            "team_id",
            "teamId",
            "nexus_vm_id",
            "nexusVmId",
            "target_revision",
            "targetRevision",
            "target_runtime",
            "targetRuntime",
            "state",
            "prev_image",
            "prevImage",
            "target_image",
            "targetImage",
            "source",
            "error",
            "actor",
            "drain_started_at",
            "drainStartedAt",
            "drained_at",
            "drainedAt",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            ReplacementId,
            AgentId,
            AgentName,
            TeamId,
            NexusVmId,
            TargetRevision,
            TargetRuntime,
            State,
            PrevImage,
            TargetImage,
            Source,
            Error,
            Actor,
            DrainStartedAt,
            DrainedAt,
            CreatedAt,
            UpdatedAt,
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
                            "replacementId" | "replacement_id" => Ok(GeneratedField::ReplacementId),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "nexusVmId" | "nexus_vm_id" => Ok(GeneratedField::NexusVmId),
                            "targetRevision" | "target_revision" => Ok(GeneratedField::TargetRevision),
                            "targetRuntime" | "target_runtime" => Ok(GeneratedField::TargetRuntime),
                            "state" => Ok(GeneratedField::State),
                            "prevImage" | "prev_image" => Ok(GeneratedField::PrevImage),
                            "targetImage" | "target_image" => Ok(GeneratedField::TargetImage),
                            "source" => Ok(GeneratedField::Source),
                            "error" => Ok(GeneratedField::Error),
                            "actor" => Ok(GeneratedField::Actor),
                            "drainStartedAt" | "drain_started_at" => Ok(GeneratedField::DrainStartedAt),
                            "drainedAt" | "drained_at" => Ok(GeneratedField::DrainedAt),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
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
            type Value = ReplacementStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ReplacementStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReplacementStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut replacement_id__ = None;
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut team_id__ = None;
                let mut nexus_vm_id__ = None;
                let mut target_revision__ = None;
                let mut target_runtime__ = None;
                let mut state__ = None;
                let mut prev_image__ = None;
                let mut target_image__ = None;
                let mut source__ = None;
                let mut error__ = None;
                let mut actor__ = None;
                let mut drain_started_at__ = None;
                let mut drained_at__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::ReplacementId => {
                            if replacement_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replacementId"));
                            }
                            replacement_id__ = Some(map_.next_value()?);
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
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NexusVmId => {
                            if nexus_vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nexusVmId"));
                            }
                            nexus_vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetRevision => {
                            if target_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetRevision"));
                            }
                            target_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TargetRuntime => {
                            if target_runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetRuntime"));
                            }
                            target_runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PrevImage => {
                            if prev_image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prevImage"));
                            }
                            prev_image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetImage => {
                            if target_image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetImage"));
                            }
                            target_image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::DrainStartedAt => {
                            if drain_started_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drainStartedAt"));
                            }
                            drain_started_at__ = map_.next_value()?;
                        }
                        GeneratedField::DrainedAt => {
                            if drained_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drainedAt"));
                            }
                            drained_at__ = map_.next_value()?;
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
                Ok(ReplacementStatus {
                    meta: meta__,
                    replacement_id: replacement_id__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    nexus_vm_id: nexus_vm_id__.unwrap_or_default(),
                    target_revision: target_revision__.unwrap_or_default(),
                    target_runtime: target_runtime__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    prev_image: prev_image__.unwrap_or_default(),
                    target_image: target_image__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    actor: actor__,
                    drain_started_at: drain_started_at__,
                    drained_at: drained_at__,
                    created_at: created_at__,
                    updated_at: updated_at__,
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ReplacementStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RolloutAgentEntry {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.agent_name.is_empty() {
            len += 1;
        }
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.action.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if !self.from_account.is_empty() {
            len += 1;
        }
        if !self.from_model.is_empty() {
            len += 1;
        }
        if !self.to_model.is_empty() {
            len += 1;
        }
        if !self.replacement_id.is_empty() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.RolloutAgentEntry", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if !self.from_account.is_empty() {
            struct_ser.serialize_field("from_account", &self.from_account)?;
        }
        if !self.from_model.is_empty() {
            struct_ser.serialize_field("from_model", &self.from_model)?;
        }
        if !self.to_model.is_empty() {
            struct_ser.serialize_field("to_model", &self.to_model)?;
        }
        if !self.replacement_id.is_empty() {
            struct_ser.serialize_field("replacement_id", &self.replacement_id)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RolloutAgentEntry {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "agent_name",
            "agentName",
            "team_id",
            "teamId",
            "action",
            "status",
            "reason",
            "from_account",
            "fromAccount",
            "from_model",
            "fromModel",
            "to_model",
            "toModel",
            "replacement_id",
            "replacementId",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            AgentName,
            TeamId,
            Action,
            Status,
            Reason,
            FromAccount,
            FromModel,
            ToModel,
            ReplacementId,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "action" => Ok(GeneratedField::Action),
                            "status" => Ok(GeneratedField::Status),
                            "reason" => Ok(GeneratedField::Reason),
                            "fromAccount" | "from_account" => Ok(GeneratedField::FromAccount),
                            "fromModel" | "from_model" => Ok(GeneratedField::FromModel),
                            "toModel" | "to_model" => Ok(GeneratedField::ToModel),
                            "replacementId" | "replacement_id" => Ok(GeneratedField::ReplacementId),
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
            type Value = RolloutAgentEntry;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.RolloutAgentEntry")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RolloutAgentEntry, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut team_id__ = None;
                let mut action__ = None;
                let mut status__ = None;
                let mut reason__ = None;
                let mut from_account__ = None;
                let mut from_model__ = None;
                let mut to_model__ = None;
                let mut replacement_id__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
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
                        GeneratedField::FromAccount => {
                            if from_account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fromAccount"));
                            }
                            from_account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FromModel => {
                            if from_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fromModel"));
                            }
                            from_model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToModel => {
                            if to_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toModel"));
                            }
                            to_model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReplacementId => {
                            if replacement_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replacementId"));
                            }
                            replacement_id__ = Some(map_.next_value()?);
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
                Ok(RolloutAgentEntry {
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    action: action__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    from_account: from_account__.unwrap_or_default(),
                    from_model: from_model__.unwrap_or_default(),
                    to_model: to_model__.unwrap_or_default(),
                    replacement_id: replacement_id__.unwrap_or_default(),
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.RolloutAgentEntry", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RolloutStatus {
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
        if !self.rollout_id.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.preset.is_empty() {
            len += 1;
        }
        if !self.scope.is_empty() {
            len += 1;
        }
        if !self.team_id.is_empty() {
            len += 1;
        }
        if self.actor.is_some() {
            len += 1;
        }
        if !self.message.is_empty() {
            len += 1;
        }
        if self.confirmed_all_agents {
            len += 1;
        }
        if self.switched != 0 {
            len += 1;
        }
        if self.total != 0 {
            len += 1;
        }
        if !self.agents.is_empty() {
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
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.RolloutStatus", len)?;
        if let Some(v) = self.meta.as_ref() {
            struct_ser.serialize_field("meta", v)?;
        }
        if !self.rollout_id.is_empty() {
            struct_ser.serialize_field("rollout_id", &self.rollout_id)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.preset.is_empty() {
            struct_ser.serialize_field("preset", &self.preset)?;
        }
        if !self.scope.is_empty() {
            struct_ser.serialize_field("scope", &self.scope)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if let Some(v) = self.actor.as_ref() {
            struct_ser.serialize_field("actor", v)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if self.confirmed_all_agents {
            struct_ser.serialize_field("confirmed_all_agents", &self.confirmed_all_agents)?;
        }
        if self.switched != 0 {
            struct_ser.serialize_field("switched", &self.switched)?;
        }
        if self.total != 0 {
            struct_ser.serialize_field("total", &self.total)?;
        }
        if !self.agents.is_empty() {
            struct_ser.serialize_field("agents", &self.agents)?;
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
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RolloutStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "meta",
            "rollout_id",
            "rolloutId",
            "state",
            "account",
            "model",
            "preset",
            "scope",
            "team_id",
            "teamId",
            "actor",
            "message",
            "confirmed_all_agents",
            "confirmedAllAgents",
            "switched",
            "total",
            "agents",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
            "finished_at",
            "finishedAt",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Meta,
            RolloutId,
            State,
            Account,
            Model,
            Preset,
            Scope,
            TeamId,
            Actor,
            Message,
            ConfirmedAllAgents,
            Switched,
            Total,
            Agents,
            CreatedAt,
            UpdatedAt,
            FinishedAt,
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
                            "rolloutId" | "rollout_id" => Ok(GeneratedField::RolloutId),
                            "state" => Ok(GeneratedField::State),
                            "account" => Ok(GeneratedField::Account),
                            "model" => Ok(GeneratedField::Model),
                            "preset" => Ok(GeneratedField::Preset),
                            "scope" => Ok(GeneratedField::Scope),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "actor" => Ok(GeneratedField::Actor),
                            "message" => Ok(GeneratedField::Message),
                            "confirmedAllAgents" | "confirmed_all_agents" => Ok(GeneratedField::ConfirmedAllAgents),
                            "switched" => Ok(GeneratedField::Switched),
                            "total" => Ok(GeneratedField::Total),
                            "agents" => Ok(GeneratedField::Agents),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "finishedAt" | "finished_at" => Ok(GeneratedField::FinishedAt),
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
            type Value = RolloutStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.RolloutStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RolloutStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut meta__ = None;
                let mut rollout_id__ = None;
                let mut state__ = None;
                let mut account__ = None;
                let mut model__ = None;
                let mut preset__ = None;
                let mut scope__ = None;
                let mut team_id__ = None;
                let mut actor__ = None;
                let mut message__ = None;
                let mut confirmed_all_agents__ = None;
                let mut switched__ = None;
                let mut total__ = None;
                let mut agents__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut finished_at__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Meta => {
                            if meta__.is_some() {
                                return Err(serde::de::Error::duplicate_field("meta"));
                            }
                            meta__ = map_.next_value()?;
                        }
                        GeneratedField::RolloutId => {
                            if rollout_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rolloutId"));
                            }
                            rollout_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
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
                        GeneratedField::Preset => {
                            if preset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preset"));
                            }
                            preset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Scope => {
                            if scope__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scope"));
                            }
                            scope__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = map_.next_value()?;
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ConfirmedAllAgents => {
                            if confirmed_all_agents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("confirmedAllAgents"));
                            }
                            confirmed_all_agents__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Switched => {
                            if switched__.is_some() {
                                return Err(serde::de::Error::duplicate_field("switched"));
                            }
                            switched__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Total => {
                            if total__.is_some() {
                                return Err(serde::de::Error::duplicate_field("total"));
                            }
                            total__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Agents => {
                            if agents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agents"));
                            }
                            agents__ = Some(map_.next_value()?);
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
                Ok(RolloutStatus {
                    meta: meta__,
                    rollout_id: rollout_id__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    preset: preset__.unwrap_or_default(),
                    scope: scope__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    actor: actor__,
                    message: message__.unwrap_or_default(),
                    confirmed_all_agents: confirmed_all_agents__.unwrap_or_default(),
                    switched: switched__.unwrap_or_default(),
                    total: total__.unwrap_or_default(),
                    agents: agents__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    finished_at: finished_at__,
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.RolloutStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ToolSetRef {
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
        if self.revision != 0 {
            len += 1;
        }
        if !self.env.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ToolSetRef", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.revision != 0 {
            struct_ser.serialize_field("revision", &self.revision)?;
        }
        if !self.env.is_empty() {
            struct_ser.serialize_field("env", &self.env)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ToolSetRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "revision",
            "env",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Revision,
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
                            "name" => Ok(GeneratedField::Name),
                            "revision" => Ok(GeneratedField::Revision),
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
            type Value = ToolSetRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ToolSetRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ToolSetRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut revision__ = None;
                let mut env__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Revision => {
                            if revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revision"));
                            }
                            revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Env => {
                            if env__.is_some() {
                                return Err(serde::de::Error::duplicate_field("env"));
                            }
                            env__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ToolSetRef {
                    name: name__.unwrap_or_default(),
                    revision: revision__.unwrap_or_default(),
                    env: env__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ToolSetRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WakeAgentRequest {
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
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.message_id.is_empty() {
            len += 1;
        }
        if !self.requested_by.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.WakeAgentRequest", len)?;
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.message_id.is_empty() {
            struct_ser.serialize_field("message_id", &self.message_id)?;
        }
        if !self.requested_by.is_empty() {
            struct_ser.serialize_field("requested_by", &self.requested_by)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WakeAgentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "reason",
            "channel",
            "message_id",
            "messageId",
            "requested_by",
            "requestedBy",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Reason,
            Channel,
            MessageId,
            RequestedBy,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "channel" => Ok(GeneratedField::Channel),
                            "messageId" | "message_id" => Ok(GeneratedField::MessageId),
                            "requestedBy" | "requested_by" => Ok(GeneratedField::RequestedBy),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WakeAgentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.WakeAgentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WakeAgentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut reason__ = None;
                let mut channel__ = None;
                let mut message_id__ = None;
                let mut requested_by__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MessageId => {
                            if message_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("messageId"));
                            }
                            message_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RequestedBy => {
                            if requested_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("requestedBy"));
                            }
                            requested_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WakeAgentRequest {
                    reason: reason__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    message_id: message_id__.unwrap_or_default(),
                    requested_by: requested_by__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.WakeAgentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WakeAgentResponse {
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
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.nexus_vm_id.is_empty() {
            len += 1;
        }
        if self.recreated.is_some() {
            len += 1;
        }
        if self.retry_after_seconds != 0 {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.WakeAgentResponse", len)?;
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.nexus_vm_id.is_empty() {
            struct_ser.serialize_field("nexus_vm_id", &self.nexus_vm_id)?;
        }
        if let Some(v) = self.recreated.as_ref() {
            struct_ser.serialize_field("recreated", v)?;
        }
        if self.retry_after_seconds != 0 {
            struct_ser.serialize_field("retry_after_seconds", &self.retry_after_seconds)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WakeAgentResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "status",
            "agent_id",
            "agentId",
            "nexus_vm_id",
            "nexusVmId",
            "recreated",
            "retry_after_seconds",
            "retryAfterSeconds",
            "error",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Status,
            AgentId,
            NexusVmId,
            Recreated,
            RetryAfterSeconds,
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
                            "status" => Ok(GeneratedField::Status),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "nexusVmId" | "nexus_vm_id" => Ok(GeneratedField::NexusVmId),
                            "recreated" => Ok(GeneratedField::Recreated),
                            "retryAfterSeconds" | "retry_after_seconds" => Ok(GeneratedField::RetryAfterSeconds),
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
            type Value = WakeAgentResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.WakeAgentResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WakeAgentResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut status__ = None;
                let mut agent_id__ = None;
                let mut nexus_vm_id__ = None;
                let mut recreated__ = None;
                let mut retry_after_seconds__ = None;
                let mut error__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NexusVmId => {
                            if nexus_vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nexusVmId"));
                            }
                            nexus_vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Recreated => {
                            if recreated__.is_some() {
                                return Err(serde::de::Error::duplicate_field("recreated"));
                            }
                            recreated__ = map_.next_value()?;
                        }
                        GeneratedField::RetryAfterSeconds => {
                            if retry_after_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("retryAfterSeconds"));
                            }
                            retry_after_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WakeAgentResponse {
                    status: status__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    nexus_vm_id: nexus_vm_id__.unwrap_or_default(),
                    recreated: recreated__,
                    retry_after_seconds: retry_after_seconds__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.WakeAgentResponse", FIELDS, GeneratedVisitor)
    }
}
