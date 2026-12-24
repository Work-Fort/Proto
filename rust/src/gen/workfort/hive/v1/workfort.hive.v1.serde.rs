// @generated
impl serde::Serialize for AccountRollout {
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
        if !self.actor.is_empty() {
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
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AccountRollout", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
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
        if !self.actor.is_empty() {
            struct_ser.serialize_field("actor", &self.actor)?;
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
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AccountRollout {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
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
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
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
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AccountRollout;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AccountRollout")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AccountRollout, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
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
                            actor__ = Some(map_.next_value()?);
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AccountRollout {
                    id: id__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    preset: preset__.unwrap_or_default(),
                    scope: scope__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    actor: actor__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    confirmed_all_agents: confirmed_all_agents__.unwrap_or_default(),
                    switched: switched__.unwrap_or_default(),
                    total: total__.unwrap_or_default(),
                    agents: agents__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                    finished_at: finished_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AccountRollout", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AcquireReplacementLockRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.holder.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if self.ttl_seconds != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AcquireReplacementLockRequest", len)?;
        if !self.holder.is_empty() {
            struct_ser.serialize_field("holder", &self.holder)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if self.ttl_seconds != 0 {
            struct_ser.serialize_field("ttl_seconds", &self.ttl_seconds)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AcquireReplacementLockRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "holder",
            "reason",
            "ttl_seconds",
            "ttlSeconds",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Holder,
            Reason,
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
                            "holder" => Ok(GeneratedField::Holder),
                            "reason" => Ok(GeneratedField::Reason),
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
            type Value = AcquireReplacementLockRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AcquireReplacementLockRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AcquireReplacementLockRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut holder__ = None;
                let mut reason__ = None;
                let mut ttl_seconds__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Holder => {
                            if holder__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holder"));
                            }
                            holder__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TtlSeconds => {
                            if ttl_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ttlSeconds"));
                            }
                            ttl_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AcquireReplacementLockRequest {
                    holder: holder__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    ttl_seconds: ttl_seconds__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AcquireReplacementLockRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentAssignment {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.role.is_empty() {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        if !self.workflow_id.is_empty() {
            len += 1;
        }
        if self.lease_expires_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentAssignment", len)?;
        if !self.role.is_empty() {
            struct_ser.serialize_field("role", &self.role)?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if !self.workflow_id.is_empty() {
            struct_ser.serialize_field("workflow_id", &self.workflow_id)?;
        }
        if let Some(v) = self.lease_expires_at.as_ref() {
            struct_ser.serialize_field("lease_expires_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentAssignment {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "role",
            "project",
            "workflow_id",
            "workflowId",
            "lease_expires_at",
            "leaseExpiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Role,
            Project,
            WorkflowId,
            LeaseExpiresAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "role" => Ok(GeneratedField::Role),
                            "project" => Ok(GeneratedField::Project),
                            "workflowId" | "workflow_id" => Ok(GeneratedField::WorkflowId),
                            "leaseExpiresAt" | "lease_expires_at" => Ok(GeneratedField::LeaseExpiresAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentAssignment;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentAssignment")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentAssignment, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut role__ = None;
                let mut project__ = None;
                let mut workflow_id__ = None;
                let mut lease_expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Role => {
                            if role__.is_some() {
                                return Err(serde::de::Error::duplicate_field("role"));
                            }
                            role__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::WorkflowId => {
                            if workflow_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("workflowId"));
                            }
                            workflow_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeaseExpiresAt => {
                            if lease_expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leaseExpiresAt"));
                            }
                            lease_expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentAssignment {
                    role: role__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                    workflow_id: workflow_id__.unwrap_or_default(),
                    lease_expires_at: lease_expires_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentAssignment", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentCard {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.lead_id.is_empty() {
            len += 1;
        }
        if self.profile.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentCard", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.lead_id.is_empty() {
            struct_ser.serialize_field("lead_id", &self.lead_id)?;
        }
        if let Some(v) = self.profile.as_ref() {
            struct_ser.serialize_field("profile", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentCard {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "team_id",
            "teamId",
            "lead_id",
            "leadId",
            "profile",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            TeamId,
            LeadId,
            Profile,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "leadId" | "lead_id" => Ok(GeneratedField::LeadId),
                            "profile" => Ok(GeneratedField::Profile),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentCard;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentCard")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentCard, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut team_id__ = None;
                let mut lead_id__ = None;
                let mut profile__ = None;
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
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeadId => {
                            if lead_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leadId"));
                            }
                            lead_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Profile => {
                            if profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profile"));
                            }
                            profile__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentCard {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    lead_id: lead_id__.unwrap_or_default(),
                    profile: profile__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentCard", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentCardProfile {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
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
        if self.settings.is_some() {
            len += 1;
        }
        if self.profile_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentCardProfile", len)?;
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
        if let Some(v) = self.settings.as_ref() {
            struct_ser.serialize_field("settings", v)?;
        }
        if self.profile_revision != 0 {
            struct_ser.serialize_field("profile_revision", &self.profile_revision)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentCardProfile {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account_kind",
            "accountKind",
            "runtime",
            "harness",
            "provider",
            "model",
            "settings",
            "profile_revision",
            "profileRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AccountKind,
            Runtime,
            Harness,
            Provider,
            Model,
            Settings,
            ProfileRevision,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "accountKind" | "account_kind" => Ok(GeneratedField::AccountKind),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "harness" => Ok(GeneratedField::Harness),
                            "provider" => Ok(GeneratedField::Provider),
                            "model" => Ok(GeneratedField::Model),
                            "settings" => Ok(GeneratedField::Settings),
                            "profileRevision" | "profile_revision" => Ok(GeneratedField::ProfileRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentCardProfile;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentCardProfile")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentCardProfile, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account_kind__ = None;
                let mut runtime__ = None;
                let mut harness__ = None;
                let mut provider__ = None;
                let mut model__ = None;
                let mut settings__ = None;
                let mut profile_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Settings => {
                            if settings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("settings"));
                            }
                            settings__ = map_.next_value()?;
                        }
                        GeneratedField::ProfileRevision => {
                            if profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profileRevision"));
                            }
                            profile_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentCardProfile {
                    account_kind: account_kind__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    harness: harness__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    settings: settings__,
                    profile_revision: profile_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentCardProfile", FIELDS, GeneratedVisitor)
    }
}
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
impl serde::Serialize for AgentHandoff {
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
        if !self.content.is_empty() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentHandoff", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.content.is_empty() {
            struct_ser.serialize_field("content", &self.content)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentHandoff {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "content",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            Content,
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
                            "content" => Ok(GeneratedField::Content),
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
            type Value = AgentHandoff;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentHandoff")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentHandoff, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut content__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Content => {
                            if content__.is_some() {
                                return Err(serde::de::Error::duplicate_field("content"));
                            }
                            content__ = Some(map_.next_value()?);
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
                Ok(AgentHandoff {
                    agent_id: agent_id__.unwrap_or_default(),
                    content: content__.unwrap_or_default(),
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentHandoff", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentPermission {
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
        if !self.permission_id.is_empty() {
            len += 1;
        }
        if !self.scope_team_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentPermission", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.permission_id.is_empty() {
            struct_ser.serialize_field("permission_id", &self.permission_id)?;
        }
        if !self.scope_team_id.is_empty() {
            struct_ser.serialize_field("scope_team_id", &self.scope_team_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentPermission {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "AgentID",
            "permission_id",
            "PermissionID",
            "scope_team_id",
            "ScopeTeamID",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            PermissionId,
            ScopeTeamId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "AgentID" | "agent_id" => Ok(GeneratedField::AgentId),
                            "PermissionID" | "permission_id" => Ok(GeneratedField::PermissionId),
                            "ScopeTeamID" | "scope_team_id" => Ok(GeneratedField::ScopeTeamId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentPermission;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentPermission")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentPermission, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut permission_id__ = None;
                let mut scope_team_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("AgentID"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PermissionId => {
                            if permission_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("PermissionID"));
                            }
                            permission_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScopeTeamId => {
                            if scope_team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ScopeTeamID"));
                            }
                            scope_team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentPermission {
                    agent_id: agent_id__.unwrap_or_default(),
                    permission_id: permission_id__.unwrap_or_default(),
                    scope_team_id: scope_team_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentPermission", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentPermissionGrant {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.permission.is_empty() {
            len += 1;
        }
        if !self.scope_team_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentPermissionGrant", len)?;
        if !self.permission.is_empty() {
            struct_ser.serialize_field("permission", &self.permission)?;
        }
        if !self.scope_team_id.is_empty() {
            struct_ser.serialize_field("scope_team_id", &self.scope_team_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentPermissionGrant {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "permission",
            "scope_team_id",
            "scopeTeamId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Permission,
            ScopeTeamId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "permission" => Ok(GeneratedField::Permission),
                            "scopeTeamId" | "scope_team_id" => Ok(GeneratedField::ScopeTeamId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentPermissionGrant;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentPermissionGrant")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentPermissionGrant, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut permission__ = None;
                let mut scope_team_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Permission => {
                            if permission__.is_some() {
                                return Err(serde::de::Error::duplicate_field("permission"));
                            }
                            permission__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ScopeTeamId => {
                            if scope_team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopeTeamId"));
                            }
                            scope_team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentPermissionGrant {
                    permission: permission__.unwrap_or_default(),
                    scope_team_id: scope_team_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentPermissionGrant", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentProfile {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if self.profile.is_some() {
            len += 1;
        }
        if self.team_default.is_some() {
            len += 1;
        }
        if self.effective.is_some() {
            len += 1;
        }
        if !self.warnings.is_empty() {
            len += 1;
        }
        if self.auto_switch_off_list {
            len += 1;
        }
        if self.replacement_queued {
            len += 1;
        }
        if !self.pending_reason.is_empty() {
            len += 1;
        }
        if self.runtime_switchable {
            len += 1;
        }
        if !self.served_runtimes.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentProfile", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if let Some(v) = self.profile.as_ref() {
            struct_ser.serialize_field("profile", v)?;
        }
        if let Some(v) = self.team_default.as_ref() {
            struct_ser.serialize_field("team_default", v)?;
        }
        if let Some(v) = self.effective.as_ref() {
            struct_ser.serialize_field("effective", v)?;
        }
        if !self.warnings.is_empty() {
            struct_ser.serialize_field("warnings", &self.warnings)?;
        }
        if self.auto_switch_off_list {
            struct_ser.serialize_field("auto_switch_off_list", &self.auto_switch_off_list)?;
        }
        if self.replacement_queued {
            struct_ser.serialize_field("replacement_queued", &self.replacement_queued)?;
        }
        if !self.pending_reason.is_empty() {
            struct_ser.serialize_field("pending_reason", &self.pending_reason)?;
        }
        if self.runtime_switchable {
            struct_ser.serialize_field("runtime_switchable", &self.runtime_switchable)?;
        }
        if !self.served_runtimes.is_empty() {
            struct_ser.serialize_field("served_runtimes", &self.served_runtimes)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentProfile {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "team_id",
            "teamId",
            "profile",
            "team_default",
            "teamDefault",
            "effective",
            "warnings",
            "auto_switch_off_list",
            "autoSwitchOffList",
            "replacement_queued",
            "replacementQueued",
            "pending_reason",
            "pendingReason",
            "runtime_switchable",
            "runtimeSwitchable",
            "served_runtimes",
            "servedRuntimes",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            TeamId,
            Profile,
            TeamDefault,
            Effective,
            Warnings,
            AutoSwitchOffList,
            ReplacementQueued,
            PendingReason,
            RuntimeSwitchable,
            ServedRuntimes,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "profile" => Ok(GeneratedField::Profile),
                            "teamDefault" | "team_default" => Ok(GeneratedField::TeamDefault),
                            "effective" => Ok(GeneratedField::Effective),
                            "warnings" => Ok(GeneratedField::Warnings),
                            "autoSwitchOffList" | "auto_switch_off_list" => Ok(GeneratedField::AutoSwitchOffList),
                            "replacementQueued" | "replacement_queued" => Ok(GeneratedField::ReplacementQueued),
                            "pendingReason" | "pending_reason" => Ok(GeneratedField::PendingReason),
                            "runtimeSwitchable" | "runtime_switchable" => Ok(GeneratedField::RuntimeSwitchable),
                            "servedRuntimes" | "served_runtimes" => Ok(GeneratedField::ServedRuntimes),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentProfile;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentProfile")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentProfile, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut team_id__ = None;
                let mut profile__ = None;
                let mut team_default__ = None;
                let mut effective__ = None;
                let mut warnings__ = None;
                let mut auto_switch_off_list__ = None;
                let mut replacement_queued__ = None;
                let mut pending_reason__ = None;
                let mut runtime_switchable__ = None;
                let mut served_runtimes__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Profile => {
                            if profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profile"));
                            }
                            profile__ = map_.next_value()?;
                        }
                        GeneratedField::TeamDefault => {
                            if team_default__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamDefault"));
                            }
                            team_default__ = map_.next_value()?;
                        }
                        GeneratedField::Effective => {
                            if effective__.is_some() {
                                return Err(serde::de::Error::duplicate_field("effective"));
                            }
                            effective__ = map_.next_value()?;
                        }
                        GeneratedField::Warnings => {
                            if warnings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("warnings"));
                            }
                            warnings__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AutoSwitchOffList => {
                            if auto_switch_off_list__.is_some() {
                                return Err(serde::de::Error::duplicate_field("autoSwitchOffList"));
                            }
                            auto_switch_off_list__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReplacementQueued => {
                            if replacement_queued__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replacementQueued"));
                            }
                            replacement_queued__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PendingReason => {
                            if pending_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pendingReason"));
                            }
                            pending_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RuntimeSwitchable => {
                            if runtime_switchable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtimeSwitchable"));
                            }
                            runtime_switchable__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ServedRuntimes => {
                            if served_runtimes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("servedRuntimes"));
                            }
                            served_runtimes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentProfile {
                    agent_id: agent_id__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    profile: profile__,
                    team_default: team_default__,
                    effective: effective__,
                    warnings: warnings__.unwrap_or_default(),
                    auto_switch_off_list: auto_switch_off_list__.unwrap_or_default(),
                    replacement_queued: replacement_queued__.unwrap_or_default(),
                    pending_reason: pending_reason__.unwrap_or_default(),
                    runtime_switchable: runtime_switchable__.unwrap_or_default(),
                    served_runtimes: served_runtimes__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentProfile", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for AgentRecord {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.lead_id.is_empty() {
            len += 1;
        }
        if !self.nexus_vm_id.is_empty() {
            len += 1;
        }
        if !self.tool_set.is_empty() {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        if !self.assigned_role.is_empty() {
            len += 1;
        }
        if !self.current_project.is_empty() {
            len += 1;
        }
        if !self.current_workflow_id.is_empty() {
            len += 1;
        }
        if self.lease_expires_at.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.switch.is_some() {
            len += 1;
        }
        if !self.roles.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentRecord", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.lead_id.is_empty() {
            struct_ser.serialize_field("lead_id", &self.lead_id)?;
        }
        if !self.nexus_vm_id.is_empty() {
            struct_ser.serialize_field("nexus_vm_id", &self.nexus_vm_id)?;
        }
        if !self.tool_set.is_empty() {
            struct_ser.serialize_field("tool_set", &self.tool_set)?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if !self.assigned_role.is_empty() {
            struct_ser.serialize_field("assigned_role", &self.assigned_role)?;
        }
        if !self.current_project.is_empty() {
            struct_ser.serialize_field("current_project", &self.current_project)?;
        }
        if !self.current_workflow_id.is_empty() {
            struct_ser.serialize_field("current_workflow_id", &self.current_workflow_id)?;
        }
        if let Some(v) = self.lease_expires_at.as_ref() {
            struct_ser.serialize_field("lease_expires_at", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.switch.as_ref() {
            struct_ser.serialize_field("switch", v)?;
        }
        if !self.roles.is_empty() {
            struct_ser.serialize_field("roles", &self.roles)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentRecord {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "ID",
            "name",
            "Name",
            "team_id",
            "TeamID",
            "model",
            "Model",
            "runtime",
            "Runtime",
            "lead_id",
            "LeadID",
            "nexus_vm_id",
            "NexusVMID",
            "tool_set",
            "ToolSet",
            "project",
            "Project",
            "assigned_role",
            "AssignedRole",
            "current_project",
            "CurrentProject",
            "current_workflow_id",
            "CurrentWorkflowID",
            "lease_expires_at",
            "LeaseExpiresAt",
            "created_at",
            "CreatedAt",
            "updated_at",
            "UpdatedAt",
            "switch",
            "Switch",
            "roles",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            TeamId,
            Model,
            Runtime,
            LeadId,
            NexusVmId,
            ToolSet,
            Project,
            AssignedRole,
            CurrentProject,
            CurrentWorkflowId,
            LeaseExpiresAt,
            CreatedAt,
            UpdatedAt,
            Switch,
            Roles,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "ID" | "id" => Ok(GeneratedField::Id),
                            "Name" | "name" => Ok(GeneratedField::Name),
                            "TeamID" | "team_id" => Ok(GeneratedField::TeamId),
                            "Model" | "model" => Ok(GeneratedField::Model),
                            "Runtime" | "runtime" => Ok(GeneratedField::Runtime),
                            "LeadID" | "lead_id" => Ok(GeneratedField::LeadId),
                            "NexusVMID" | "nexus_vm_id" => Ok(GeneratedField::NexusVmId),
                            "ToolSet" | "tool_set" => Ok(GeneratedField::ToolSet),
                            "Project" | "project" => Ok(GeneratedField::Project),
                            "AssignedRole" | "assigned_role" => Ok(GeneratedField::AssignedRole),
                            "CurrentProject" | "current_project" => Ok(GeneratedField::CurrentProject),
                            "CurrentWorkflowID" | "current_workflow_id" => Ok(GeneratedField::CurrentWorkflowId),
                            "LeaseExpiresAt" | "lease_expires_at" => Ok(GeneratedField::LeaseExpiresAt),
                            "CreatedAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "UpdatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "Switch" | "switch" => Ok(GeneratedField::Switch),
                            "roles" => Ok(GeneratedField::Roles),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentRecord;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentRecord")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentRecord, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut team_id__ = None;
                let mut model__ = None;
                let mut runtime__ = None;
                let mut lead_id__ = None;
                let mut nexus_vm_id__ = None;
                let mut tool_set__ = None;
                let mut project__ = None;
                let mut assigned_role__ = None;
                let mut current_project__ = None;
                let mut current_workflow_id__ = None;
                let mut lease_expires_at__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                let mut switch__ = None;
                let mut roles__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ID"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("TeamID"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeadId => {
                            if lead_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("LeadID"));
                            }
                            lead_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NexusVmId => {
                            if nexus_vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("NexusVMID"));
                            }
                            nexus_vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToolSet => {
                            if tool_set__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ToolSet"));
                            }
                            tool_set__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AssignedRole => {
                            if assigned_role__.is_some() {
                                return Err(serde::de::Error::duplicate_field("AssignedRole"));
                            }
                            assigned_role__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentProject => {
                            if current_project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("CurrentProject"));
                            }
                            current_project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentWorkflowId => {
                            if current_workflow_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("CurrentWorkflowID"));
                            }
                            current_workflow_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeaseExpiresAt => {
                            if lease_expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("LeaseExpiresAt"));
                            }
                            lease_expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("CreatedAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("UpdatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::Switch => {
                            if switch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Switch"));
                            }
                            switch__ = map_.next_value()?;
                        }
                        GeneratedField::Roles => {
                            if roles__.is_some() {
                                return Err(serde::de::Error::duplicate_field("roles"));
                            }
                            roles__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentRecord {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    lead_id: lead_id__.unwrap_or_default(),
                    nexus_vm_id: nexus_vm_id__.unwrap_or_default(),
                    tool_set: tool_set__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                    assigned_role: assigned_role__.unwrap_or_default(),
                    current_project: current_project__.unwrap_or_default(),
                    current_workflow_id: current_workflow_id__.unwrap_or_default(),
                    lease_expires_at: lease_expires_at__,
                    created_at: created_at__,
                    updated_at: updated_at__,
                    switch: switch__,
                    roles: roles__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentRecord", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentReplacement {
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
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.nexus_vm_id.is_empty() {
            len += 1;
        }
        if self.target_revision != 0 {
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
        if !self.error.is_empty() {
            len += 1;
        }
        if !self.hold_check.is_empty() {
            len += 1;
        }
        if !self.hold_id.is_empty() {
            len += 1;
        }
        if self.resize.is_some() {
            len += 1;
        }
        if !self.actor.is_empty() {
            len += 1;
        }
        if !self.source.is_empty() {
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
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentReplacement", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.nexus_vm_id.is_empty() {
            struct_ser.serialize_field("nexus_vm_id", &self.nexus_vm_id)?;
        }
        if self.target_revision != 0 {
            struct_ser.serialize_field("target_revision", &self.target_revision)?;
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
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if !self.hold_check.is_empty() {
            struct_ser.serialize_field("hold_check", &self.hold_check)?;
        }
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
        }
        if let Some(v) = self.resize.as_ref() {
            struct_ser.serialize_field("resize", v)?;
        }
        if !self.actor.is_empty() {
            struct_ser.serialize_field("actor", &self.actor)?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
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
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentReplacement {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "agent_id",
            "agentId",
            "nexus_vm_id",
            "nexusVmId",
            "target_revision",
            "targetRevision",
            "state",
            "prev_image",
            "prevImage",
            "target_image",
            "targetImage",
            "error",
            "hold_check",
            "holdCheck",
            "hold_id",
            "holdId",
            "resize",
            "actor",
            "source",
            "drain_started_at",
            "drainStartedAt",
            "drained_at",
            "drainedAt",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            AgentId,
            NexusVmId,
            TargetRevision,
            State,
            PrevImage,
            TargetImage,
            Error,
            HoldCheck,
            HoldId,
            Resize,
            Actor,
            Source,
            DrainStartedAt,
            DrainedAt,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "nexusVmId" | "nexus_vm_id" => Ok(GeneratedField::NexusVmId),
                            "targetRevision" | "target_revision" => Ok(GeneratedField::TargetRevision),
                            "state" => Ok(GeneratedField::State),
                            "prevImage" | "prev_image" => Ok(GeneratedField::PrevImage),
                            "targetImage" | "target_image" => Ok(GeneratedField::TargetImage),
                            "error" => Ok(GeneratedField::Error),
                            "holdCheck" | "hold_check" => Ok(GeneratedField::HoldCheck),
                            "holdId" | "hold_id" => Ok(GeneratedField::HoldId),
                            "resize" => Ok(GeneratedField::Resize),
                            "actor" => Ok(GeneratedField::Actor),
                            "source" => Ok(GeneratedField::Source),
                            "drainStartedAt" | "drain_started_at" => Ok(GeneratedField::DrainStartedAt),
                            "drainedAt" | "drained_at" => Ok(GeneratedField::DrainedAt),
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
            type Value = AgentReplacement;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentReplacement")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentReplacement, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut agent_id__ = None;
                let mut nexus_vm_id__ = None;
                let mut target_revision__ = None;
                let mut state__ = None;
                let mut prev_image__ = None;
                let mut target_image__ = None;
                let mut error__ = None;
                let mut hold_check__ = None;
                let mut hold_id__ = None;
                let mut resize__ = None;
                let mut actor__ = None;
                let mut source__ = None;
                let mut drain_started_at__ = None;
                let mut drained_at__ = None;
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
                        GeneratedField::TargetRevision => {
                            if target_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetRevision"));
                            }
                            target_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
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
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HoldCheck => {
                            if hold_check__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdCheck"));
                            }
                            hold_check__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Resize => {
                            if resize__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resize"));
                            }
                            resize__ = map_.next_value()?;
                        }
                        GeneratedField::Actor => {
                            if actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actor"));
                            }
                            actor__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentReplacement {
                    id: id__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    nexus_vm_id: nexus_vm_id__.unwrap_or_default(),
                    target_revision: target_revision__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    prev_image: prev_image__.unwrap_or_default(),
                    target_image: target_image__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    hold_check: hold_check__.unwrap_or_default(),
                    hold_id: hold_id__.unwrap_or_default(),
                    resize: resize__,
                    actor: actor__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                    drain_started_at: drain_started_at__,
                    drained_at: drained_at__,
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentReplacement", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentRoleAssignment {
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
        if !self.role_id.is_empty() {
            len += 1;
        }
        if self.priority != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentRoleAssignment", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.role_id.is_empty() {
            struct_ser.serialize_field("role_id", &self.role_id)?;
        }
        if self.priority != 0 {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentRoleAssignment {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "AgentID",
            "role_id",
            "RoleID",
            "priority",
            "Priority",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            RoleId,
            Priority,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "AgentID" | "agent_id" => Ok(GeneratedField::AgentId),
                            "RoleID" | "role_id" => Ok(GeneratedField::RoleId),
                            "Priority" | "priority" => Ok(GeneratedField::Priority),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentRoleAssignment;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentRoleAssignment")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentRoleAssignment, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut role_id__ = None;
                let mut priority__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("AgentID"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RoleId => {
                            if role_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("RoleID"));
                            }
                            role_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Priority"));
                            }
                            priority__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentRoleAssignment {
                    agent_id: agent_id__.unwrap_or_default(),
                    role_id: role_id__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentRoleAssignment", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentSwitchState {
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
        if !self.step.is_empty() {
            len += 1;
        }
        if self.now {
            len += 1;
        }
        if !self.error.is_empty() {
            len += 1;
        }
        if !self.changed_by.is_empty() {
            len += 1;
        }
        if self.changed_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentSwitchState", len)?;
        if self.enabled {
            struct_ser.serialize_field("enabled", &self.enabled)?;
        }
        if !self.step.is_empty() {
            struct_ser.serialize_field("step", &self.step)?;
        }
        if self.now {
            struct_ser.serialize_field("now", &self.now)?;
        }
        if !self.error.is_empty() {
            struct_ser.serialize_field("error", &self.error)?;
        }
        if !self.changed_by.is_empty() {
            struct_ser.serialize_field("changed_by", &self.changed_by)?;
        }
        if let Some(v) = self.changed_at.as_ref() {
            struct_ser.serialize_field("changed_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentSwitchState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "enabled",
            "step",
            "now",
            "error",
            "changed_by",
            "changedBy",
            "changed_at",
            "changedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Enabled,
            Step,
            Now,
            Error,
            ChangedBy,
            ChangedAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "step" => Ok(GeneratedField::Step),
                            "now" => Ok(GeneratedField::Now),
                            "error" => Ok(GeneratedField::Error),
                            "changedBy" | "changed_by" => Ok(GeneratedField::ChangedBy),
                            "changedAt" | "changed_at" => Ok(GeneratedField::ChangedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentSwitchState;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentSwitchState")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentSwitchState, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut enabled__ = None;
                let mut step__ = None;
                let mut now__ = None;
                let mut error__ = None;
                let mut changed_by__ = None;
                let mut changed_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Enabled => {
                            if enabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enabled"));
                            }
                            enabled__ = Some(map_.next_value()?);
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
                        GeneratedField::Error => {
                            if error__.is_some() {
                                return Err(serde::de::Error::duplicate_field("error"));
                            }
                            error__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChangedBy => {
                            if changed_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("changedBy"));
                            }
                            changed_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChangedAt => {
                            if changed_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("changedAt"));
                            }
                            changed_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentSwitchState {
                    enabled: enabled__.unwrap_or_default(),
                    step: step__.unwrap_or_default(),
                    now: now__.unwrap_or_default(),
                    error: error__.unwrap_or_default(),
                    changed_by: changed_by__.unwrap_or_default(),
                    changed_at: changed_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentSwitchState", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentVerifiedState {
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
        if !self.verified_image.is_empty() {
            len += 1;
        }
        if !self.last_managed_image.is_empty() {
            len += 1;
        }
        if self.verified_profile.is_some() {
            len += 1;
        }
        if self.verified_profile_saved {
            len += 1;
        }
        if self.verified_profile_revision != 0 {
            len += 1;
        }
        if !self.verified_profile_hash.is_empty() {
            len += 1;
        }
        if self.verified_at.is_some() {
            len += 1;
        }
        if !self.verified_actor.is_empty() {
            len += 1;
        }
        if !self.verified_source.is_empty() {
            len += 1;
        }
        if !self.last_recovery_key.is_empty() {
            len += 1;
        }
        if self.last_recovery_at.is_some() {
            len += 1;
        }
        if !self.last_recovery_replacement_id.is_empty() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AgentVerifiedState", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.verified_image.is_empty() {
            struct_ser.serialize_field("verified_image", &self.verified_image)?;
        }
        if !self.last_managed_image.is_empty() {
            struct_ser.serialize_field("last_managed_image", &self.last_managed_image)?;
        }
        if let Some(v) = self.verified_profile.as_ref() {
            struct_ser.serialize_field("verified_profile", v)?;
        }
        if self.verified_profile_saved {
            struct_ser.serialize_field("verified_profile_saved", &self.verified_profile_saved)?;
        }
        if self.verified_profile_revision != 0 {
            struct_ser.serialize_field("verified_profile_revision", &self.verified_profile_revision)?;
        }
        if !self.verified_profile_hash.is_empty() {
            struct_ser.serialize_field("verified_profile_hash", &self.verified_profile_hash)?;
        }
        if let Some(v) = self.verified_at.as_ref() {
            struct_ser.serialize_field("verified_at", v)?;
        }
        if !self.verified_actor.is_empty() {
            struct_ser.serialize_field("verified_actor", &self.verified_actor)?;
        }
        if !self.verified_source.is_empty() {
            struct_ser.serialize_field("verified_source", &self.verified_source)?;
        }
        if !self.last_recovery_key.is_empty() {
            struct_ser.serialize_field("last_recovery_key", &self.last_recovery_key)?;
        }
        if let Some(v) = self.last_recovery_at.as_ref() {
            struct_ser.serialize_field("last_recovery_at", v)?;
        }
        if !self.last_recovery_replacement_id.is_empty() {
            struct_ser.serialize_field("last_recovery_replacement_id", &self.last_recovery_replacement_id)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentVerifiedState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "verified_image",
            "verifiedImage",
            "last_managed_image",
            "lastManagedImage",
            "verified_profile",
            "verifiedProfile",
            "verified_profile_saved",
            "verifiedProfileSaved",
            "verified_profile_revision",
            "verifiedProfileRevision",
            "verified_profile_hash",
            "verifiedProfileHash",
            "verified_at",
            "verifiedAt",
            "verified_actor",
            "verifiedActor",
            "verified_source",
            "verifiedSource",
            "last_recovery_key",
            "lastRecoveryKey",
            "last_recovery_at",
            "lastRecoveryAt",
            "last_recovery_replacement_id",
            "lastRecoveryReplacementId",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            VerifiedImage,
            LastManagedImage,
            VerifiedProfile,
            VerifiedProfileSaved,
            VerifiedProfileRevision,
            VerifiedProfileHash,
            VerifiedAt,
            VerifiedActor,
            VerifiedSource,
            LastRecoveryKey,
            LastRecoveryAt,
            LastRecoveryReplacementId,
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
                            "verifiedImage" | "verified_image" => Ok(GeneratedField::VerifiedImage),
                            "lastManagedImage" | "last_managed_image" => Ok(GeneratedField::LastManagedImage),
                            "verifiedProfile" | "verified_profile" => Ok(GeneratedField::VerifiedProfile),
                            "verifiedProfileSaved" | "verified_profile_saved" => Ok(GeneratedField::VerifiedProfileSaved),
                            "verifiedProfileRevision" | "verified_profile_revision" => Ok(GeneratedField::VerifiedProfileRevision),
                            "verifiedProfileHash" | "verified_profile_hash" => Ok(GeneratedField::VerifiedProfileHash),
                            "verifiedAt" | "verified_at" => Ok(GeneratedField::VerifiedAt),
                            "verifiedActor" | "verified_actor" => Ok(GeneratedField::VerifiedActor),
                            "verifiedSource" | "verified_source" => Ok(GeneratedField::VerifiedSource),
                            "lastRecoveryKey" | "last_recovery_key" => Ok(GeneratedField::LastRecoveryKey),
                            "lastRecoveryAt" | "last_recovery_at" => Ok(GeneratedField::LastRecoveryAt),
                            "lastRecoveryReplacementId" | "last_recovery_replacement_id" => Ok(GeneratedField::LastRecoveryReplacementId),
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
            type Value = AgentVerifiedState;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AgentVerifiedState")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentVerifiedState, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut verified_image__ = None;
                let mut last_managed_image__ = None;
                let mut verified_profile__ = None;
                let mut verified_profile_saved__ = None;
                let mut verified_profile_revision__ = None;
                let mut verified_profile_hash__ = None;
                let mut verified_at__ = None;
                let mut verified_actor__ = None;
                let mut verified_source__ = None;
                let mut last_recovery_key__ = None;
                let mut last_recovery_at__ = None;
                let mut last_recovery_replacement_id__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VerifiedImage => {
                            if verified_image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedImage"));
                            }
                            verified_image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastManagedImage => {
                            if last_managed_image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastManagedImage"));
                            }
                            last_managed_image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VerifiedProfile => {
                            if verified_profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedProfile"));
                            }
                            verified_profile__ = map_.next_value()?;
                        }
                        GeneratedField::VerifiedProfileSaved => {
                            if verified_profile_saved__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedProfileSaved"));
                            }
                            verified_profile_saved__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VerifiedProfileRevision => {
                            if verified_profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedProfileRevision"));
                            }
                            verified_profile_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::VerifiedProfileHash => {
                            if verified_profile_hash__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedProfileHash"));
                            }
                            verified_profile_hash__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VerifiedAt => {
                            if verified_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedAt"));
                            }
                            verified_at__ = map_.next_value()?;
                        }
                        GeneratedField::VerifiedActor => {
                            if verified_actor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedActor"));
                            }
                            verified_actor__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VerifiedSource => {
                            if verified_source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedSource"));
                            }
                            verified_source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastRecoveryKey => {
                            if last_recovery_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastRecoveryKey"));
                            }
                            last_recovery_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastRecoveryAt => {
                            if last_recovery_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastRecoveryAt"));
                            }
                            last_recovery_at__ = map_.next_value()?;
                        }
                        GeneratedField::LastRecoveryReplacementId => {
                            if last_recovery_replacement_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastRecoveryReplacementId"));
                            }
                            last_recovery_replacement_id__ = Some(map_.next_value()?);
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
                Ok(AgentVerifiedState {
                    agent_id: agent_id__.unwrap_or_default(),
                    verified_image: verified_image__.unwrap_or_default(),
                    last_managed_image: last_managed_image__.unwrap_or_default(),
                    verified_profile: verified_profile__,
                    verified_profile_saved: verified_profile_saved__.unwrap_or_default(),
                    verified_profile_revision: verified_profile_revision__.unwrap_or_default(),
                    verified_profile_hash: verified_profile_hash__.unwrap_or_default(),
                    verified_at: verified_at__,
                    verified_actor: verified_actor__.unwrap_or_default(),
                    verified_source: verified_source__.unwrap_or_default(),
                    last_recovery_key: last_recovery_key__.unwrap_or_default(),
                    last_recovery_at: last_recovery_at__,
                    last_recovery_replacement_id: last_recovery_replacement_id__.unwrap_or_default(),
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AgentVerifiedState", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ApiKey {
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
        if !self.principal.is_empty() {
            len += 1;
        }
        if !self.key_prefix.is_empty() {
            len += 1;
        }
        if !self.scopes.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        if self.revoked_at.is_some() {
            len += 1;
        }
        if self.last_used_at.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ApiKey", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if !self.key_prefix.is_empty() {
            struct_ser.serialize_field("key_prefix", &self.key_prefix)?;
        }
        if !self.scopes.is_empty() {
            struct_ser.serialize_field("scopes", &self.scopes)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        if let Some(v) = self.revoked_at.as_ref() {
            struct_ser.serialize_field("revoked_at", v)?;
        }
        if let Some(v) = self.last_used_at.as_ref() {
            struct_ser.serialize_field("last_used_at", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ApiKey {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "principal",
            "key_prefix",
            "keyPrefix",
            "scopes",
            "expires_at",
            "expiresAt",
            "revoked_at",
            "revokedAt",
            "last_used_at",
            "lastUsedAt",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            Principal,
            KeyPrefix,
            Scopes,
            ExpiresAt,
            RevokedAt,
            LastUsedAt,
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
                            "principal" => Ok(GeneratedField::Principal),
                            "keyPrefix" | "key_prefix" => Ok(GeneratedField::KeyPrefix),
                            "scopes" => Ok(GeneratedField::Scopes),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "revokedAt" | "revoked_at" => Ok(GeneratedField::RevokedAt),
                            "lastUsedAt" | "last_used_at" => Ok(GeneratedField::LastUsedAt),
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
            type Value = ApiKey;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ApiKey")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ApiKey, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut principal__ = None;
                let mut key_prefix__ = None;
                let mut scopes__ = None;
                let mut expires_at__ = None;
                let mut revoked_at__ = None;
                let mut last_used_at__ = None;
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
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::KeyPrefix => {
                            if key_prefix__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keyPrefix"));
                            }
                            key_prefix__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Scopes => {
                            if scopes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopes"));
                            }
                            scopes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::RevokedAt => {
                            if revoked_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revokedAt"));
                            }
                            revoked_at__ = map_.next_value()?;
                        }
                        GeneratedField::LastUsedAt => {
                            if last_used_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastUsedAt"));
                            }
                            last_used_at__ = map_.next_value()?;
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
                Ok(ApiKey {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    key_prefix: key_prefix__.unwrap_or_default(),
                    scopes: scopes__.unwrap_or_default(),
                    expires_at: expires_at__,
                    revoked_at: revoked_at__,
                    last_used_at: last_used_at__,
                    created_at: created_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ApiKey", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AppliedProfileStatus {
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
        if self.applied_profile_revision != 0 {
            len += 1;
        }
        if !self.applied_runtime.is_empty() {
            len += 1;
        }
        if !self.applied_harness.is_empty() {
            len += 1;
        }
        if !self.applied_model.is_empty() {
            len += 1;
        }
        if self.applied_at.is_some() {
            len += 1;
        }
        if self.profile_revision != 0 {
            len += 1;
        }
        if self.in_sync {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AppliedProfileStatus", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if self.applied_profile_revision != 0 {
            struct_ser.serialize_field("applied_profile_revision", &self.applied_profile_revision)?;
        }
        if !self.applied_runtime.is_empty() {
            struct_ser.serialize_field("applied_runtime", &self.applied_runtime)?;
        }
        if !self.applied_harness.is_empty() {
            struct_ser.serialize_field("applied_harness", &self.applied_harness)?;
        }
        if !self.applied_model.is_empty() {
            struct_ser.serialize_field("applied_model", &self.applied_model)?;
        }
        if let Some(v) = self.applied_at.as_ref() {
            struct_ser.serialize_field("applied_at", v)?;
        }
        if self.profile_revision != 0 {
            struct_ser.serialize_field("profile_revision", &self.profile_revision)?;
        }
        if self.in_sync {
            struct_ser.serialize_field("in_sync", &self.in_sync)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AppliedProfileStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "applied_profile_revision",
            "appliedProfileRevision",
            "applied_runtime",
            "appliedRuntime",
            "applied_harness",
            "appliedHarness",
            "applied_model",
            "appliedModel",
            "applied_at",
            "appliedAt",
            "profile_revision",
            "profileRevision",
            "in_sync",
            "inSync",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            AppliedProfileRevision,
            AppliedRuntime,
            AppliedHarness,
            AppliedModel,
            AppliedAt,
            ProfileRevision,
            InSync,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "appliedProfileRevision" | "applied_profile_revision" => Ok(GeneratedField::AppliedProfileRevision),
                            "appliedRuntime" | "applied_runtime" => Ok(GeneratedField::AppliedRuntime),
                            "appliedHarness" | "applied_harness" => Ok(GeneratedField::AppliedHarness),
                            "appliedModel" | "applied_model" => Ok(GeneratedField::AppliedModel),
                            "appliedAt" | "applied_at" => Ok(GeneratedField::AppliedAt),
                            "profileRevision" | "profile_revision" => Ok(GeneratedField::ProfileRevision),
                            "inSync" | "in_sync" => Ok(GeneratedField::InSync),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AppliedProfileStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AppliedProfileStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AppliedProfileStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut applied_profile_revision__ = None;
                let mut applied_runtime__ = None;
                let mut applied_harness__ = None;
                let mut applied_model__ = None;
                let mut applied_at__ = None;
                let mut profile_revision__ = None;
                let mut in_sync__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppliedProfileRevision => {
                            if applied_profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedProfileRevision"));
                            }
                            applied_profile_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::AppliedRuntime => {
                            if applied_runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedRuntime"));
                            }
                            applied_runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppliedHarness => {
                            if applied_harness__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedHarness"));
                            }
                            applied_harness__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppliedModel => {
                            if applied_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedModel"));
                            }
                            applied_model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppliedAt => {
                            if applied_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedAt"));
                            }
                            applied_at__ = map_.next_value()?;
                        }
                        GeneratedField::ProfileRevision => {
                            if profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profileRevision"));
                            }
                            profile_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::InSync => {
                            if in_sync__.is_some() {
                                return Err(serde::de::Error::duplicate_field("inSync"));
                            }
                            in_sync__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AppliedProfileStatus {
                    agent_id: agent_id__.unwrap_or_default(),
                    applied_profile_revision: applied_profile_revision__.unwrap_or_default(),
                    applied_runtime: applied_runtime__.unwrap_or_default(),
                    applied_harness: applied_harness__.unwrap_or_default(),
                    applied_model: applied_model__.unwrap_or_default(),
                    applied_at: applied_at__,
                    profile_revision: profile_revision__.unwrap_or_default(),
                    in_sync: in_sync__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AppliedProfileStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AuthzResource {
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
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.serial.is_empty() {
            len += 1;
        }
        if !self.owner.is_empty() {
            len += 1;
        }
        if !self.team.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AuthzResource", len)?;
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.serial.is_empty() {
            struct_ser.serialize_field("serial", &self.serial)?;
        }
        if !self.owner.is_empty() {
            struct_ser.serialize_field("owner", &self.owner)?;
        }
        if !self.team.is_empty() {
            struct_ser.serialize_field("team", &self.team)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AuthzResource {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "type",
            "kind",
            "serial",
            "owner",
            "team",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
            Kind,
            Serial,
            Owner,
            Team,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "kind" => Ok(GeneratedField::Kind),
                            "serial" => Ok(GeneratedField::Serial),
                            "owner" => Ok(GeneratedField::Owner),
                            "team" => Ok(GeneratedField::Team),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AuthzResource;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AuthzResource")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AuthzResource, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                let mut kind__ = None;
                let mut serial__ = None;
                let mut owner__ = None;
                let mut team__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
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
                        GeneratedField::Owner => {
                            if owner__.is_some() {
                                return Err(serde::de::Error::duplicate_field("owner"));
                            }
                            owner__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Team => {
                            if team__.is_some() {
                                return Err(serde::de::Error::duplicate_field("team"));
                            }
                            team__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AuthzResource {
                    r#type: r#type__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    serial: serial__.unwrap_or_default(),
                    owner: owner__.unwrap_or_default(),
                    team: team__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AuthzResource", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AutoSwitchAccount {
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
        if !self.model.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AutoSwitchAccount", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AutoSwitchAccount {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "model",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            Model,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "model" => Ok(GeneratedField::Model),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AutoSwitchAccount;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AutoSwitchAccount")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AutoSwitchAccount, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut model__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AutoSwitchAccount {
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AutoSwitchAccount", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AutoSwitchAgent {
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
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if self.switching {
            len += 1;
        }
        if self.off_list {
            len += 1;
        }
        if !self.accounts.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AutoSwitchAgent", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if self.switching {
            struct_ser.serialize_field("switching", &self.switching)?;
        }
        if self.off_list {
            struct_ser.serialize_field("off_list", &self.off_list)?;
        }
        if !self.accounts.is_empty() {
            struct_ser.serialize_field("accounts", &self.accounts)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AutoSwitchAgent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "account",
            "model",
            "switching",
            "off_list",
            "offList",
            "accounts",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            Account,
            Model,
            Switching,
            OffList,
            Accounts,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "account" => Ok(GeneratedField::Account),
                            "model" => Ok(GeneratedField::Model),
                            "switching" => Ok(GeneratedField::Switching),
                            "offList" | "off_list" => Ok(GeneratedField::OffList),
                            "accounts" => Ok(GeneratedField::Accounts),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AutoSwitchAgent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AutoSwitchAgent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AutoSwitchAgent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut account__ = None;
                let mut model__ = None;
                let mut switching__ = None;
                let mut off_list__ = None;
                let mut accounts__ = None;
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
                        GeneratedField::Switching => {
                            if switching__.is_some() {
                                return Err(serde::de::Error::duplicate_field("switching"));
                            }
                            switching__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OffList => {
                            if off_list__.is_some() {
                                return Err(serde::de::Error::duplicate_field("offList"));
                            }
                            off_list__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Accounts => {
                            if accounts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("accounts"));
                            }
                            accounts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AutoSwitchAgent {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    switching: switching__.unwrap_or_default(),
                    off_list: off_list__.unwrap_or_default(),
                    accounts: accounts__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AutoSwitchAgent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AutoSwitchSetting {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.enabled.is_some() {
            len += 1;
        }
        if !self.accounts.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AutoSwitchSetting", len)?;
        if let Some(v) = self.enabled.as_ref() {
            struct_ser.serialize_field("enabled", v)?;
        }
        if !self.accounts.is_empty() {
            struct_ser.serialize_field("accounts", &self.accounts)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AutoSwitchSetting {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "enabled",
            "accounts",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Enabled,
            Accounts,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "accounts" => Ok(GeneratedField::Accounts),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AutoSwitchSetting;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AutoSwitchSetting")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AutoSwitchSetting, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut enabled__ = None;
                let mut accounts__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Enabled => {
                            if enabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enabled"));
                            }
                            enabled__ = map_.next_value()?;
                        }
                        GeneratedField::Accounts => {
                            if accounts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("accounts"));
                            }
                            accounts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AutoSwitchSetting {
                    enabled: enabled__,
                    accounts: accounts__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AutoSwitchSetting", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AutoSwitchTarget {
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
        if !self.model.is_empty() {
            len += 1;
        }
        if self.usable.is_some() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.AutoSwitchTarget", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if let Some(v) = self.usable.as_ref() {
            struct_ser.serialize_field("usable", v)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AutoSwitchTarget {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "model",
            "usable",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            Model,
            Usable,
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
                            "account" => Ok(GeneratedField::Account),
                            "model" => Ok(GeneratedField::Model),
                            "usable" => Ok(GeneratedField::Usable),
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
            type Value = AutoSwitchTarget;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.AutoSwitchTarget")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AutoSwitchTarget, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut model__ = None;
                let mut usable__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Usable => {
                            if usable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("usable"));
                            }
                            usable__ = map_.next_value()?;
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
                Ok(AutoSwitchTarget {
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    usable: usable__,
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.AutoSwitchTarget", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CandidateQuota {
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
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.group.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CandidateQuota", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.group.is_empty() {
            struct_ser.serialize_field("group", &self.group)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CandidateQuota {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "account",
            "group",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            Account,
            Group,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "account" => Ok(GeneratedField::Account),
                            "group" => Ok(GeneratedField::Group),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CandidateQuota;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CandidateQuota")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CandidateQuota, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut account__ = None;
                let mut group__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Group => {
                            if group__.is_some() {
                                return Err(serde::de::Error::duplicate_field("group"));
                            }
                            group__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CandidateQuota {
                    provider: provider__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    group: group__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CandidateQuota", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CatalogModel {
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
        if !self.display_name.is_empty() {
            len += 1;
        }
        if self.context_window.is_some() {
            len += 1;
        }
        if self.max_context_window.is_some() {
            len += 1;
        }
        if self.auto_compact_token_limit.is_some() {
            len += 1;
        }
        if self.effective_context_window_percent.is_some() {
            len += 1;
        }
        if self.default_settings.is_some() {
            len += 1;
        }
        if !self.features.is_empty() {
            len += 1;
        }
        if !self.canonical_model.is_empty() {
            len += 1;
        }
        if !self.allot_group.is_empty() {
            len += 1;
        }
        if !self.preset.is_empty() {
            len += 1;
        }
        if !self.tier.is_empty() {
            len += 1;
        }
        if self.settings.is_some() {
            len += 1;
        }
        if self.discovered_at.is_some() {
            len += 1;
        }
        if self.last_seen_at.is_some() {
            len += 1;
        }
        if self.unavailable_since.is_some() {
            len += 1;
        }
        if self.hidden {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CatalogModel", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if let Some(v) = self.context_window.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("context_window", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.max_context_window.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("max_context_window", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.auto_compact_token_limit.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("auto_compact_token_limit", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.effective_context_window_percent.as_ref() {
            struct_ser.serialize_field("effective_context_window_percent", v)?;
        }
        if let Some(v) = self.default_settings.as_ref() {
            struct_ser.serialize_field("default_settings", v)?;
        }
        if !self.features.is_empty() {
            struct_ser.serialize_field("features", &self.features)?;
        }
        if !self.canonical_model.is_empty() {
            struct_ser.serialize_field("canonical_model", &self.canonical_model)?;
        }
        if !self.allot_group.is_empty() {
            struct_ser.serialize_field("allot_group", &self.allot_group)?;
        }
        if !self.preset.is_empty() {
            struct_ser.serialize_field("preset", &self.preset)?;
        }
        if !self.tier.is_empty() {
            struct_ser.serialize_field("tier", &self.tier)?;
        }
        if let Some(v) = self.settings.as_ref() {
            struct_ser.serialize_field("settings", v)?;
        }
        if let Some(v) = self.discovered_at.as_ref() {
            struct_ser.serialize_field("discovered_at", v)?;
        }
        if let Some(v) = self.last_seen_at.as_ref() {
            struct_ser.serialize_field("last_seen_at", v)?;
        }
        if let Some(v) = self.unavailable_since.as_ref() {
            struct_ser.serialize_field("unavailable_since", v)?;
        }
        if self.hidden {
            struct_ser.serialize_field("hidden", &self.hidden)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CatalogModel {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "display_name",
            "displayName",
            "context_window",
            "contextWindow",
            "max_context_window",
            "maxContextWindow",
            "auto_compact_token_limit",
            "autoCompactTokenLimit",
            "effective_context_window_percent",
            "effectiveContextWindowPercent",
            "default_settings",
            "defaultSettings",
            "features",
            "canonical_model",
            "canonicalModel",
            "allot_group",
            "allotGroup",
            "preset",
            "tier",
            "settings",
            "discovered_at",
            "discoveredAt",
            "last_seen_at",
            "lastSeenAt",
            "unavailable_since",
            "unavailableSince",
            "hidden",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            DisplayName,
            ContextWindow,
            MaxContextWindow,
            AutoCompactTokenLimit,
            EffectiveContextWindowPercent,
            DefaultSettings,
            Features,
            CanonicalModel,
            AllotGroup,
            Preset,
            Tier,
            Settings,
            DiscoveredAt,
            LastSeenAt,
            UnavailableSince,
            Hidden,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "contextWindow" | "context_window" => Ok(GeneratedField::ContextWindow),
                            "maxContextWindow" | "max_context_window" => Ok(GeneratedField::MaxContextWindow),
                            "autoCompactTokenLimit" | "auto_compact_token_limit" => Ok(GeneratedField::AutoCompactTokenLimit),
                            "effectiveContextWindowPercent" | "effective_context_window_percent" => Ok(GeneratedField::EffectiveContextWindowPercent),
                            "defaultSettings" | "default_settings" => Ok(GeneratedField::DefaultSettings),
                            "features" => Ok(GeneratedField::Features),
                            "canonicalModel" | "canonical_model" => Ok(GeneratedField::CanonicalModel),
                            "allotGroup" | "allot_group" => Ok(GeneratedField::AllotGroup),
                            "preset" => Ok(GeneratedField::Preset),
                            "tier" => Ok(GeneratedField::Tier),
                            "settings" => Ok(GeneratedField::Settings),
                            "discoveredAt" | "discovered_at" => Ok(GeneratedField::DiscoveredAt),
                            "lastSeenAt" | "last_seen_at" => Ok(GeneratedField::LastSeenAt),
                            "unavailableSince" | "unavailable_since" => Ok(GeneratedField::UnavailableSince),
                            "hidden" => Ok(GeneratedField::Hidden),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CatalogModel;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CatalogModel")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CatalogModel, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut display_name__ = None;
                let mut context_window__ = None;
                let mut max_context_window__ = None;
                let mut auto_compact_token_limit__ = None;
                let mut effective_context_window_percent__ = None;
                let mut default_settings__ = None;
                let mut features__ = None;
                let mut canonical_model__ = None;
                let mut allot_group__ = None;
                let mut preset__ = None;
                let mut tier__ = None;
                let mut settings__ = None;
                let mut discovered_at__ = None;
                let mut last_seen_at__ = None;
                let mut unavailable_since__ = None;
                let mut hidden__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContextWindow => {
                            if context_window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contextWindow"));
                            }
                            context_window__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::MaxContextWindow => {
                            if max_context_window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxContextWindow"));
                            }
                            max_context_window__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::AutoCompactTokenLimit => {
                            if auto_compact_token_limit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("autoCompactTokenLimit"));
                            }
                            auto_compact_token_limit__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::EffectiveContextWindowPercent => {
                            if effective_context_window_percent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("effectiveContextWindowPercent"));
                            }
                            effective_context_window_percent__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::DefaultSettings => {
                            if default_settings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("defaultSettings"));
                            }
                            default_settings__ = map_.next_value()?;
                        }
                        GeneratedField::Features => {
                            if features__.is_some() {
                                return Err(serde::de::Error::duplicate_field("features"));
                            }
                            features__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CanonicalModel => {
                            if canonical_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canonicalModel"));
                            }
                            canonical_model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllotGroup => {
                            if allot_group__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allotGroup"));
                            }
                            allot_group__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Preset => {
                            if preset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preset"));
                            }
                            preset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tier => {
                            if tier__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tier"));
                            }
                            tier__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Settings => {
                            if settings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("settings"));
                            }
                            settings__ = map_.next_value()?;
                        }
                        GeneratedField::DiscoveredAt => {
                            if discovered_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("discoveredAt"));
                            }
                            discovered_at__ = map_.next_value()?;
                        }
                        GeneratedField::LastSeenAt => {
                            if last_seen_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastSeenAt"));
                            }
                            last_seen_at__ = map_.next_value()?;
                        }
                        GeneratedField::UnavailableSince => {
                            if unavailable_since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unavailableSince"));
                            }
                            unavailable_since__ = map_.next_value()?;
                        }
                        GeneratedField::Hidden => {
                            if hidden__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hidden"));
                            }
                            hidden__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CatalogModel {
                    id: id__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    context_window: context_window__,
                    max_context_window: max_context_window__,
                    auto_compact_token_limit: auto_compact_token_limit__,
                    effective_context_window_percent: effective_context_window_percent__,
                    default_settings: default_settings__,
                    features: features__.unwrap_or_default(),
                    canonical_model: canonical_model__.unwrap_or_default(),
                    allot_group: allot_group__.unwrap_or_default(),
                    preset: preset__.unwrap_or_default(),
                    tier: tier__.unwrap_or_default(),
                    settings: settings__,
                    discovered_at: discovered_at__,
                    last_seen_at: last_seen_at__,
                    unavailable_since: unavailable_since__,
                    hidden: hidden__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CatalogModel", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CatalogModelsResponse {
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
        if !self.kind.is_empty() {
            len += 1;
        }
        if self.added != 0 {
            len += 1;
        }
        if !self.models.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CatalogModelsResponse", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if self.added != 0 {
            struct_ser.serialize_field("added", &self.added)?;
        }
        if !self.models.is_empty() {
            struct_ser.serialize_field("models", &self.models)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CatalogModelsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "kind",
            "added",
            "models",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            Kind,
            Added,
            Models,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "kind" => Ok(GeneratedField::Kind),
                            "added" => Ok(GeneratedField::Added),
                            "models" => Ok(GeneratedField::Models),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CatalogModelsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CatalogModelsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CatalogModelsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut kind__ = None;
                let mut added__ = None;
                let mut models__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Added => {
                            if added__.is_some() {
                                return Err(serde::de::Error::duplicate_field("added"));
                            }
                            added__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Models => {
                            if models__.is_some() {
                                return Err(serde::de::Error::duplicate_field("models"));
                            }
                            models__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CatalogModelsResponse {
                    account: account__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    added: added__.unwrap_or_default(),
                    models: models__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CatalogModelsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CheckAuthzRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.capability.is_empty() {
            len += 1;
        }
        if !self.principal.is_empty() {
            len += 1;
        }
        if self.resource.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CheckAuthzRequest", len)?;
        if !self.capability.is_empty() {
            struct_ser.serialize_field("capability", &self.capability)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if let Some(v) = self.resource.as_ref() {
            struct_ser.serialize_field("resource", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CheckAuthzRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "capability",
            "principal",
            "resource",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Capability,
            Principal,
            Resource,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "capability" => Ok(GeneratedField::Capability),
                            "principal" => Ok(GeneratedField::Principal),
                            "resource" => Ok(GeneratedField::Resource),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CheckAuthzRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CheckAuthzRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CheckAuthzRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut capability__ = None;
                let mut principal__ = None;
                let mut resource__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Capability => {
                            if capability__.is_some() {
                                return Err(serde::de::Error::duplicate_field("capability"));
                            }
                            capability__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Resource => {
                            if resource__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resource"));
                            }
                            resource__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CheckAuthzRequest {
                    capability: capability__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    resource: resource__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CheckAuthzRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CheckAuthzResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.allowed {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CheckAuthzResponse", len)?;
        if self.allowed {
            struct_ser.serialize_field("allowed", &self.allowed)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CheckAuthzResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "allowed",
            "reason",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Allowed,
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
                            "allowed" => Ok(GeneratedField::Allowed),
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
            type Value = CheckAuthzResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CheckAuthzResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CheckAuthzResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut allowed__ = None;
                let mut reason__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Allowed => {
                            if allowed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowed"));
                            }
                            allowed__ = Some(map_.next_value()?);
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
                Ok(CheckAuthzResponse {
                    allowed: allowed__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CheckAuthzResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ClaimAgentRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.role.is_empty() {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        if !self.workflow_id.is_empty() {
            len += 1;
        }
        if self.lease_ttl_seconds != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ClaimAgentRequest", len)?;
        if !self.role.is_empty() {
            struct_ser.serialize_field("role", &self.role)?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if !self.workflow_id.is_empty() {
            struct_ser.serialize_field("workflow_id", &self.workflow_id)?;
        }
        if self.lease_ttl_seconds != 0 {
            struct_ser.serialize_field("lease_ttl_seconds", &self.lease_ttl_seconds)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ClaimAgentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "role",
            "project",
            "workflow_id",
            "workflowId",
            "lease_ttl_seconds",
            "leaseTtlSeconds",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Role,
            Project,
            WorkflowId,
            LeaseTtlSeconds,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "role" => Ok(GeneratedField::Role),
                            "project" => Ok(GeneratedField::Project),
                            "workflowId" | "workflow_id" => Ok(GeneratedField::WorkflowId),
                            "leaseTtlSeconds" | "lease_ttl_seconds" => Ok(GeneratedField::LeaseTtlSeconds),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ClaimAgentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ClaimAgentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ClaimAgentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut role__ = None;
                let mut project__ = None;
                let mut workflow_id__ = None;
                let mut lease_ttl_seconds__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Role => {
                            if role__.is_some() {
                                return Err(serde::de::Error::duplicate_field("role"));
                            }
                            role__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::WorkflowId => {
                            if workflow_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("workflowId"));
                            }
                            workflow_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeaseTtlSeconds => {
                            if lease_ttl_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leaseTtlSeconds"));
                            }
                            lease_ttl_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ClaimAgentRequest {
                    role: role__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                    workflow_id: workflow_id__.unwrap_or_default(),
                    lease_ttl_seconds: lease_ttl_seconds__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ClaimAgentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateAgentRequest {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.lead_id.is_empty() {
            len += 1;
        }
        if !self.nexus_vm_id.is_empty() {
            len += 1;
        }
        if !self.tool_set.is_empty() {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CreateAgentRequest", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.lead_id.is_empty() {
            struct_ser.serialize_field("lead_id", &self.lead_id)?;
        }
        if !self.nexus_vm_id.is_empty() {
            struct_ser.serialize_field("nexus_vm_id", &self.nexus_vm_id)?;
        }
        if !self.tool_set.is_empty() {
            struct_ser.serialize_field("tool_set", &self.tool_set)?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateAgentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "team_id",
            "teamId",
            "model",
            "runtime",
            "lead_id",
            "leadId",
            "nexus_vm_id",
            "nexusVmId",
            "tool_set",
            "toolSet",
            "project",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            TeamId,
            Model,
            Runtime,
            LeadId,
            NexusVmId,
            ToolSet,
            Project,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "model" => Ok(GeneratedField::Model),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "leadId" | "lead_id" => Ok(GeneratedField::LeadId),
                            "nexusVmId" | "nexus_vm_id" => Ok(GeneratedField::NexusVmId),
                            "toolSet" | "tool_set" => Ok(GeneratedField::ToolSet),
                            "project" => Ok(GeneratedField::Project),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateAgentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CreateAgentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateAgentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut team_id__ = None;
                let mut model__ = None;
                let mut runtime__ = None;
                let mut lead_id__ = None;
                let mut nexus_vm_id__ = None;
                let mut tool_set__ = None;
                let mut project__ = None;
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
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeadId => {
                            if lead_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leadId"));
                            }
                            lead_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NexusVmId => {
                            if nexus_vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nexusVmId"));
                            }
                            nexus_vm_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToolSet => {
                            if tool_set__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolSet"));
                            }
                            tool_set__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateAgentRequest {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    lead_id: lead_id__.unwrap_or_default(),
                    nexus_vm_id: nexus_vm_id__.unwrap_or_default(),
                    tool_set: tool_set__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CreateAgentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateApiKeyRequest {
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
        if !self.principal.is_empty() {
            len += 1;
        }
        if !self.scopes.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CreateApiKeyRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if !self.scopes.is_empty() {
            struct_ser.serialize_field("scopes", &self.scopes)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateApiKeyRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "principal",
            "scopes",
            "expires_at",
            "expiresAt",
            "runtime",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Principal,
            Scopes,
            ExpiresAt,
            Runtime,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "principal" => Ok(GeneratedField::Principal),
                            "scopes" => Ok(GeneratedField::Scopes),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "runtime" => Ok(GeneratedField::Runtime),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateApiKeyRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CreateApiKeyRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateApiKeyRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut principal__ = None;
                let mut scopes__ = None;
                let mut expires_at__ = None;
                let mut runtime__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Scopes => {
                            if scopes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopes"));
                            }
                            scopes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateApiKeyRequest {
                    name: name__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    scopes: scopes__.unwrap_or_default(),
                    expires_at: expires_at__,
                    runtime: runtime__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CreateApiKeyRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateApiKeyResponse {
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
        if !self.principal.is_empty() {
            len += 1;
        }
        if !self.key_prefix.is_empty() {
            len += 1;
        }
        if !self.scopes.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        if self.revoked_at.is_some() {
            len += 1;
        }
        if self.last_used_at.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if !self.key.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CreateApiKeyResponse", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if !self.key_prefix.is_empty() {
            struct_ser.serialize_field("key_prefix", &self.key_prefix)?;
        }
        if !self.scopes.is_empty() {
            struct_ser.serialize_field("scopes", &self.scopes)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        if let Some(v) = self.revoked_at.as_ref() {
            struct_ser.serialize_field("revoked_at", v)?;
        }
        if let Some(v) = self.last_used_at.as_ref() {
            struct_ser.serialize_field("last_used_at", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        if !self.key.is_empty() {
            struct_ser.serialize_field("key", &self.key)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateApiKeyResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "principal",
            "key_prefix",
            "keyPrefix",
            "scopes",
            "expires_at",
            "expiresAt",
            "revoked_at",
            "revokedAt",
            "last_used_at",
            "lastUsedAt",
            "created_at",
            "createdAt",
            "key",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            Principal,
            KeyPrefix,
            Scopes,
            ExpiresAt,
            RevokedAt,
            LastUsedAt,
            CreatedAt,
            Key,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "principal" => Ok(GeneratedField::Principal),
                            "keyPrefix" | "key_prefix" => Ok(GeneratedField::KeyPrefix),
                            "scopes" => Ok(GeneratedField::Scopes),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "revokedAt" | "revoked_at" => Ok(GeneratedField::RevokedAt),
                            "lastUsedAt" | "last_used_at" => Ok(GeneratedField::LastUsedAt),
                            "createdAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "key" => Ok(GeneratedField::Key),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateApiKeyResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CreateApiKeyResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateApiKeyResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut principal__ = None;
                let mut key_prefix__ = None;
                let mut scopes__ = None;
                let mut expires_at__ = None;
                let mut revoked_at__ = None;
                let mut last_used_at__ = None;
                let mut created_at__ = None;
                let mut key__ = None;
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
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::KeyPrefix => {
                            if key_prefix__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keyPrefix"));
                            }
                            key_prefix__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Scopes => {
                            if scopes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scopes"));
                            }
                            scopes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::RevokedAt => {
                            if revoked_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revokedAt"));
                            }
                            revoked_at__ = map_.next_value()?;
                        }
                        GeneratedField::LastUsedAt => {
                            if last_used_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastUsedAt"));
                            }
                            last_used_at__ = map_.next_value()?;
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createdAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::Key => {
                            if key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("key"));
                            }
                            key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateApiKeyResponse {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    key_prefix: key_prefix__.unwrap_or_default(),
                    scopes: scopes__.unwrap_or_default(),
                    expires_at: expires_at__,
                    revoked_at: revoked_at__,
                    last_used_at: last_used_at__,
                    created_at: created_at__,
                    key: key__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CreateApiKeyResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateProjectRequest {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CreateProjectRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateProjectRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "team_id",
            "teamId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            TeamId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateProjectRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CreateProjectRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateProjectRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut team_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateProjectRequest {
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CreateProjectRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateTaskRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.flow_task_ref.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CreateTaskRequest", len)?;
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.flow_task_ref.is_empty() {
            struct_ser.serialize_field("flow_task_ref", &self.flow_task_ref)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateTaskRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "team_id",
            "teamId",
            "agent_id",
            "agentId",
            "title",
            "description",
            "status",
            "flow_task_ref",
            "flowTaskRef",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            TeamId,
            AgentId,
            Title,
            Description,
            Status,
            FlowTaskRef,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "title" => Ok(GeneratedField::Title),
                            "description" => Ok(GeneratedField::Description),
                            "status" => Ok(GeneratedField::Status),
                            "flowTaskRef" | "flow_task_ref" => Ok(GeneratedField::FlowTaskRef),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateTaskRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CreateTaskRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateTaskRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut team_id__ = None;
                let mut agent_id__ = None;
                let mut title__ = None;
                let mut description__ = None;
                let mut status__ = None;
                let mut flow_task_ref__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowTaskRef => {
                            if flow_task_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowTaskRef"));
                            }
                            flow_task_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateTaskRequest {
                    team_id: team_id__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    flow_task_ref: flow_task_ref__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CreateTaskRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CreateTeamRequest {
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
        if !self.slug.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        if !self.sharkfin_handle.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.CreateTeamRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.slug.is_empty() {
            struct_ser.serialize_field("slug", &self.slug)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if !self.sharkfin_handle.is_empty() {
            struct_ser.serialize_field("sharkfin_handle", &self.sharkfin_handle)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CreateTeamRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "slug",
            "display_name",
            "displayName",
            "sharkfin_handle",
            "sharkfinHandle",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Slug,
            DisplayName,
            SharkfinHandle,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "slug" => Ok(GeneratedField::Slug),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "sharkfinHandle" | "sharkfin_handle" => Ok(GeneratedField::SharkfinHandle),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CreateTeamRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.CreateTeamRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CreateTeamRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut slug__ = None;
                let mut display_name__ = None;
                let mut sharkfin_handle__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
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
                        GeneratedField::SharkfinHandle => {
                            if sharkfin_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sharkfinHandle"));
                            }
                            sharkfin_handle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CreateTeamRequest {
                    name: name__.unwrap_or_default(),
                    slug: slug__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    sharkfin_handle: sharkfin_handle__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.CreateTeamRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DirectoryPrincipal {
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
        if !self.principal.is_empty() {
            len += 1;
        }
        if !self.username.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        if !self.teams.is_empty() {
            len += 1;
        }
        if !self.team_id.is_empty() {
            len += 1;
        }
        if self.is_lead {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.DirectoryPrincipal", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if !self.username.is_empty() {
            struct_ser.serialize_field("username", &self.username)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if !self.teams.is_empty() {
            struct_ser.serialize_field("teams", &self.teams)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if self.is_lead {
            struct_ser.serialize_field("is_lead", &self.is_lead)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DirectoryPrincipal {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "principal",
            "username",
            "display_name",
            "displayName",
            "teams",
            "team_id",
            "teamId",
            "is_lead",
            "isLead",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Principal,
            Username,
            DisplayName,
            Teams,
            TeamId,
            IsLead,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "principal" => Ok(GeneratedField::Principal),
                            "username" => Ok(GeneratedField::Username),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "teams" => Ok(GeneratedField::Teams),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "isLead" | "is_lead" => Ok(GeneratedField::IsLead),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DirectoryPrincipal;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.DirectoryPrincipal")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DirectoryPrincipal, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut principal__ = None;
                let mut username__ = None;
                let mut display_name__ = None;
                let mut teams__ = None;
                let mut team_id__ = None;
                let mut is_lead__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Username => {
                            if username__.is_some() {
                                return Err(serde::de::Error::duplicate_field("username"));
                            }
                            username__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Teams => {
                            if teams__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teams"));
                            }
                            teams__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::IsLead => {
                            if is_lead__.is_some() {
                                return Err(serde::de::Error::duplicate_field("isLead"));
                            }
                            is_lead__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DirectoryPrincipal {
                    kind: kind__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    username: username__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    teams: teams__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    is_lead: is_lead__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.DirectoryPrincipal", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DirectoryProject {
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
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.DirectoryProject", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DirectoryProject {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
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
                            "id" => Ok(GeneratedField::Id),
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
            type Value = DirectoryProject;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.DirectoryProject")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DirectoryProject, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DirectoryProject {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.DirectoryProject", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DirectoryTeam {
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
        if !self.slug.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        if self.sharkfin_handle.is_some() {
            len += 1;
        }
        if !self.members.is_empty() {
            len += 1;
        }
        if !self.projects.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.DirectoryTeam", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.slug.is_empty() {
            struct_ser.serialize_field("slug", &self.slug)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if let Some(v) = self.sharkfin_handle.as_ref() {
            struct_ser.serialize_field("sharkfin_handle", v)?;
        }
        if !self.members.is_empty() {
            struct_ser.serialize_field("members", &self.members)?;
        }
        if !self.projects.is_empty() {
            struct_ser.serialize_field("projects", &self.projects)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DirectoryTeam {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "slug",
            "display_name",
            "displayName",
            "sharkfin_handle",
            "sharkfinHandle",
            "members",
            "projects",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Slug,
            DisplayName,
            SharkfinHandle,
            Members,
            Projects,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "slug" => Ok(GeneratedField::Slug),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "sharkfinHandle" | "sharkfin_handle" => Ok(GeneratedField::SharkfinHandle),
                            "members" => Ok(GeneratedField::Members),
                            "projects" => Ok(GeneratedField::Projects),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DirectoryTeam;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.DirectoryTeam")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DirectoryTeam, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut slug__ = None;
                let mut display_name__ = None;
                let mut sharkfin_handle__ = None;
                let mut members__ = None;
                let mut projects__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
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
                        GeneratedField::SharkfinHandle => {
                            if sharkfin_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sharkfinHandle"));
                            }
                            sharkfin_handle__ = map_.next_value()?;
                        }
                        GeneratedField::Members => {
                            if members__.is_some() {
                                return Err(serde::de::Error::duplicate_field("members"));
                            }
                            members__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Projects => {
                            if projects__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projects"));
                            }
                            projects__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DirectoryTeam {
                    id: id__.unwrap_or_default(),
                    slug: slug__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    sharkfin_handle: sharkfin_handle__,
                    members: members__.unwrap_or_default(),
                    projects: projects__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.DirectoryTeam", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DirectoryTeamMember {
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
        if !self.principal.is_empty() {
            len += 1;
        }
        if !self.username.is_empty() {
            len += 1;
        }
        if self.can_hold_handle {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.DirectoryTeamMember", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if !self.username.is_empty() {
            struct_ser.serialize_field("username", &self.username)?;
        }
        if self.can_hold_handle {
            struct_ser.serialize_field("can_hold_handle", &self.can_hold_handle)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DirectoryTeamMember {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "principal",
            "username",
            "can_hold_handle",
            "canHoldHandle",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Principal,
            Username,
            CanHoldHandle,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "principal" => Ok(GeneratedField::Principal),
                            "username" => Ok(GeneratedField::Username),
                            "canHoldHandle" | "can_hold_handle" => Ok(GeneratedField::CanHoldHandle),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DirectoryTeamMember;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.DirectoryTeamMember")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DirectoryTeamMember, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut principal__ = None;
                let mut username__ = None;
                let mut can_hold_handle__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Username => {
                            if username__.is_some() {
                                return Err(serde::de::Error::duplicate_field("username"));
                            }
                            username__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CanHoldHandle => {
                            if can_hold_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canHoldHandle"));
                            }
                            can_hold_handle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DirectoryTeamMember {
                    kind: kind__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    username: username__.unwrap_or_default(),
                    can_hold_handle: can_hold_handle__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.DirectoryTeamMember", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DiscoveredModel {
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
        if !self.display_name.is_empty() {
            len += 1;
        }
        if self.context_window.is_some() {
            len += 1;
        }
        if self.max_context_window.is_some() {
            len += 1;
        }
        if self.auto_compact_token_limit.is_some() {
            len += 1;
        }
        if self.effective_context_window_percent.is_some() {
            len += 1;
        }
        if self.default_settings.is_some() {
            len += 1;
        }
        if !self.features.is_empty() {
            len += 1;
        }
        if !self.canonical_model.is_empty() {
            len += 1;
        }
        if !self.allot_group.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.DiscoveredModel", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if let Some(v) = self.context_window.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("context_window", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.max_context_window.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("max_context_window", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.auto_compact_token_limit.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("auto_compact_token_limit", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.effective_context_window_percent.as_ref() {
            struct_ser.serialize_field("effective_context_window_percent", v)?;
        }
        if let Some(v) = self.default_settings.as_ref() {
            struct_ser.serialize_field("default_settings", v)?;
        }
        if !self.features.is_empty() {
            struct_ser.serialize_field("features", &self.features)?;
        }
        if !self.canonical_model.is_empty() {
            struct_ser.serialize_field("canonical_model", &self.canonical_model)?;
        }
        if !self.allot_group.is_empty() {
            struct_ser.serialize_field("allot_group", &self.allot_group)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DiscoveredModel {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "display_name",
            "displayName",
            "context_window",
            "contextWindow",
            "max_context_window",
            "maxContextWindow",
            "auto_compact_token_limit",
            "autoCompactTokenLimit",
            "effective_context_window_percent",
            "effectiveContextWindowPercent",
            "default_settings",
            "defaultSettings",
            "features",
            "canonical_model",
            "canonicalModel",
            "allot_group",
            "allotGroup",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            DisplayName,
            ContextWindow,
            MaxContextWindow,
            AutoCompactTokenLimit,
            EffectiveContextWindowPercent,
            DefaultSettings,
            Features,
            CanonicalModel,
            AllotGroup,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "contextWindow" | "context_window" => Ok(GeneratedField::ContextWindow),
                            "maxContextWindow" | "max_context_window" => Ok(GeneratedField::MaxContextWindow),
                            "autoCompactTokenLimit" | "auto_compact_token_limit" => Ok(GeneratedField::AutoCompactTokenLimit),
                            "effectiveContextWindowPercent" | "effective_context_window_percent" => Ok(GeneratedField::EffectiveContextWindowPercent),
                            "defaultSettings" | "default_settings" => Ok(GeneratedField::DefaultSettings),
                            "features" => Ok(GeneratedField::Features),
                            "canonicalModel" | "canonical_model" => Ok(GeneratedField::CanonicalModel),
                            "allotGroup" | "allot_group" => Ok(GeneratedField::AllotGroup),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DiscoveredModel;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.DiscoveredModel")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DiscoveredModel, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut display_name__ = None;
                let mut context_window__ = None;
                let mut max_context_window__ = None;
                let mut auto_compact_token_limit__ = None;
                let mut effective_context_window_percent__ = None;
                let mut default_settings__ = None;
                let mut features__ = None;
                let mut canonical_model__ = None;
                let mut allot_group__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContextWindow => {
                            if context_window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contextWindow"));
                            }
                            context_window__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::MaxContextWindow => {
                            if max_context_window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxContextWindow"));
                            }
                            max_context_window__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::AutoCompactTokenLimit => {
                            if auto_compact_token_limit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("autoCompactTokenLimit"));
                            }
                            auto_compact_token_limit__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::EffectiveContextWindowPercent => {
                            if effective_context_window_percent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("effectiveContextWindowPercent"));
                            }
                            effective_context_window_percent__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::DefaultSettings => {
                            if default_settings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("defaultSettings"));
                            }
                            default_settings__ = map_.next_value()?;
                        }
                        GeneratedField::Features => {
                            if features__.is_some() {
                                return Err(serde::de::Error::duplicate_field("features"));
                            }
                            features__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CanonicalModel => {
                            if canonical_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canonicalModel"));
                            }
                            canonical_model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllotGroup => {
                            if allot_group__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allotGroup"));
                            }
                            allot_group__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DiscoveredModel {
                    id: id__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    context_window: context_window__,
                    max_context_window: max_context_window__,
                    auto_compact_token_limit: auto_compact_token_limit__,
                    effective_context_window_percent: effective_context_window_percent__,
                    default_settings: default_settings__,
                    features: features__.unwrap_or_default(),
                    canonical_model: canonical_model__.unwrap_or_default(),
                    allot_group: allot_group__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.DiscoveredModel", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DocumentSource {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.document_id.is_empty() {
            len += 1;
        }
        if !self.level.is_empty() {
            len += 1;
        }
        if !self.owner_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.DocumentSource", len)?;
        if !self.document_id.is_empty() {
            struct_ser.serialize_field("document_id", &self.document_id)?;
        }
        if !self.level.is_empty() {
            struct_ser.serialize_field("level", &self.level)?;
        }
        if !self.owner_id.is_empty() {
            struct_ser.serialize_field("owner_id", &self.owner_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DocumentSource {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "document_id",
            "documentId",
            "level",
            "owner_id",
            "ownerId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            DocumentId,
            Level,
            OwnerId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "documentId" | "document_id" => Ok(GeneratedField::DocumentId),
                            "level" => Ok(GeneratedField::Level),
                            "ownerId" | "owner_id" => Ok(GeneratedField::OwnerId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DocumentSource;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.DocumentSource")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DocumentSource, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut document_id__ = None;
                let mut level__ = None;
                let mut owner_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::DocumentId => {
                            if document_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("documentId"));
                            }
                            document_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Level => {
                            if level__.is_some() {
                                return Err(serde::de::Error::duplicate_field("level"));
                            }
                            level__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OwnerId => {
                            if owner_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ownerId"));
                            }
                            owner_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DocumentSource {
                    document_id: document_id__.unwrap_or_default(),
                    level: level__.unwrap_or_default(),
                    owner_id: owner_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.DocumentSource", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for EffectiveProfile {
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
        if self.settings.is_some() {
            len += 1;
        }
        if self.profile_revision != 0 {
            len += 1;
        }
        if self.restart_requested_revision != 0 {
            len += 1;
        }
        if self.model_context.is_some() {
            len += 1;
        }
        if self.model_unavailable {
            len += 1;
        }
        if !self.allot_provider.is_empty() {
            len += 1;
        }
        if !self.allot_account.is_empty() {
            len += 1;
        }
        if self.applied_profile_revision.is_some() {
            len += 1;
        }
        if !self.applied_runtime.is_empty() {
            len += 1;
        }
        if !self.applied_harness.is_empty() {
            len += 1;
        }
        if !self.applied_model.is_empty() {
            len += 1;
        }
        if self.applied_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.EffectiveProfile", len)?;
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
        if let Some(v) = self.settings.as_ref() {
            struct_ser.serialize_field("settings", v)?;
        }
        if self.profile_revision != 0 {
            struct_ser.serialize_field("profile_revision", &self.profile_revision)?;
        }
        if self.restart_requested_revision != 0 {
            struct_ser.serialize_field("restart_requested_revision", &self.restart_requested_revision)?;
        }
        if let Some(v) = self.model_context.as_ref() {
            struct_ser.serialize_field("model_context", v)?;
        }
        if self.model_unavailable {
            struct_ser.serialize_field("model_unavailable", &self.model_unavailable)?;
        }
        if !self.allot_provider.is_empty() {
            struct_ser.serialize_field("allot_provider", &self.allot_provider)?;
        }
        if !self.allot_account.is_empty() {
            struct_ser.serialize_field("allot_account", &self.allot_account)?;
        }
        if let Some(v) = self.applied_profile_revision.as_ref() {
            struct_ser.serialize_field("applied_profile_revision", v)?;
        }
        if !self.applied_runtime.is_empty() {
            struct_ser.serialize_field("applied_runtime", &self.applied_runtime)?;
        }
        if !self.applied_harness.is_empty() {
            struct_ser.serialize_field("applied_harness", &self.applied_harness)?;
        }
        if !self.applied_model.is_empty() {
            struct_ser.serialize_field("applied_model", &self.applied_model)?;
        }
        if let Some(v) = self.applied_at.as_ref() {
            struct_ser.serialize_field("applied_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for EffectiveProfile {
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
            "settings",
            "profile_revision",
            "profileRevision",
            "restart_requested_revision",
            "restartRequestedRevision",
            "model_context",
            "modelContext",
            "model_unavailable",
            "modelUnavailable",
            "allot_provider",
            "allotProvider",
            "allot_account",
            "allotAccount",
            "applied_profile_revision",
            "appliedProfileRevision",
            "applied_runtime",
            "appliedRuntime",
            "applied_harness",
            "appliedHarness",
            "applied_model",
            "appliedModel",
            "applied_at",
            "appliedAt",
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
            Settings,
            ProfileRevision,
            RestartRequestedRevision,
            ModelContext,
            ModelUnavailable,
            AllotProvider,
            AllotAccount,
            AppliedProfileRevision,
            AppliedRuntime,
            AppliedHarness,
            AppliedModel,
            AppliedAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "settings" => Ok(GeneratedField::Settings),
                            "profileRevision" | "profile_revision" => Ok(GeneratedField::ProfileRevision),
                            "restartRequestedRevision" | "restart_requested_revision" => Ok(GeneratedField::RestartRequestedRevision),
                            "modelContext" | "model_context" => Ok(GeneratedField::ModelContext),
                            "modelUnavailable" | "model_unavailable" => Ok(GeneratedField::ModelUnavailable),
                            "allotProvider" | "allot_provider" => Ok(GeneratedField::AllotProvider),
                            "allotAccount" | "allot_account" => Ok(GeneratedField::AllotAccount),
                            "appliedProfileRevision" | "applied_profile_revision" => Ok(GeneratedField::AppliedProfileRevision),
                            "appliedRuntime" | "applied_runtime" => Ok(GeneratedField::AppliedRuntime),
                            "appliedHarness" | "applied_harness" => Ok(GeneratedField::AppliedHarness),
                            "appliedModel" | "applied_model" => Ok(GeneratedField::AppliedModel),
                            "appliedAt" | "applied_at" => Ok(GeneratedField::AppliedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = EffectiveProfile;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.EffectiveProfile")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<EffectiveProfile, V::Error>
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
                let mut settings__ = None;
                let mut profile_revision__ = None;
                let mut restart_requested_revision__ = None;
                let mut model_context__ = None;
                let mut model_unavailable__ = None;
                let mut allot_provider__ = None;
                let mut allot_account__ = None;
                let mut applied_profile_revision__ = None;
                let mut applied_runtime__ = None;
                let mut applied_harness__ = None;
                let mut applied_model__ = None;
                let mut applied_at__ = None;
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
                        GeneratedField::Settings => {
                            if settings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("settings"));
                            }
                            settings__ = map_.next_value()?;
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
                        GeneratedField::ModelContext => {
                            if model_context__.is_some() {
                                return Err(serde::de::Error::duplicate_field("modelContext"));
                            }
                            model_context__ = map_.next_value()?;
                        }
                        GeneratedField::ModelUnavailable => {
                            if model_unavailable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("modelUnavailable"));
                            }
                            model_unavailable__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllotProvider => {
                            if allot_provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allotProvider"));
                            }
                            allot_provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllotAccount => {
                            if allot_account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allotAccount"));
                            }
                            allot_account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppliedProfileRevision => {
                            if applied_profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedProfileRevision"));
                            }
                            applied_profile_revision__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::AppliedRuntime => {
                            if applied_runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedRuntime"));
                            }
                            applied_runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppliedHarness => {
                            if applied_harness__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedHarness"));
                            }
                            applied_harness__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppliedModel => {
                            if applied_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedModel"));
                            }
                            applied_model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AppliedAt => {
                            if applied_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedAt"));
                            }
                            applied_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(EffectiveProfile {
                    account: account__.unwrap_or_default(),
                    account_kind: account_kind__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    harness: harness__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    preset: preset__.unwrap_or_default(),
                    base_url: base_url__.unwrap_or_default(),
                    credential_ref: credential_ref__.unwrap_or_default(),
                    settings: settings__,
                    profile_revision: profile_revision__.unwrap_or_default(),
                    restart_requested_revision: restart_requested_revision__.unwrap_or_default(),
                    model_context: model_context__,
                    model_unavailable: model_unavailable__.unwrap_or_default(),
                    allot_provider: allot_provider__.unwrap_or_default(),
                    allot_account: allot_account__.unwrap_or_default(),
                    applied_profile_revision: applied_profile_revision__,
                    applied_runtime: applied_runtime__.unwrap_or_default(),
                    applied_harness: applied_harness__.unwrap_or_default(),
                    applied_model: applied_model__.unwrap_or_default(),
                    applied_at: applied_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.EffectiveProfile", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for HeldAgent {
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
        if !self.hold_check.is_empty() {
            len += 1;
        }
        if !self.hold_id.is_empty() {
            len += 1;
        }
        if !self.detail.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.HeldAgent", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.agent_name.is_empty() {
            struct_ser.serialize_field("agent_name", &self.agent_name)?;
        }
        if !self.hold_check.is_empty() {
            struct_ser.serialize_field("hold_check", &self.hold_check)?;
        }
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
        }
        if !self.detail.is_empty() {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for HeldAgent {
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
            "hold_check",
            "holdCheck",
            "hold_id",
            "holdId",
            "detail",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            AgentName,
            HoldCheck,
            HoldId,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "agentName" | "agent_name" => Ok(GeneratedField::AgentName),
                            "holdCheck" | "hold_check" => Ok(GeneratedField::HoldCheck),
                            "holdId" | "hold_id" => Ok(GeneratedField::HoldId),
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
            type Value = HeldAgent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.HeldAgent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<HeldAgent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut agent_name__ = None;
                let mut hold_check__ = None;
                let mut hold_id__ = None;
                let mut detail__ = None;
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
                        GeneratedField::HoldCheck => {
                            if hold_check__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdCheck"));
                            }
                            hold_check__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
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
                Ok(HeldAgent {
                    agent_id: agent_id__.unwrap_or_default(),
                    agent_name: agent_name__.unwrap_or_default(),
                    hold_check: hold_check__.unwrap_or_default(),
                    hold_id: hold_id__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.HeldAgent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for KeptSignIn {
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
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.credential_ref.is_empty() {
            len += 1;
        }
        if !self.base_url.is_empty() {
            len += 1;
        }
        if !self.state.is_empty() {
            len += 1;
        }
        if self.connected {
            len += 1;
        }
        if !self.start_id.is_empty() {
            len += 1;
        }
        if self.start_requested_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.KeptSignIn", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.credential_ref.is_empty() {
            struct_ser.serialize_field("credential_ref", &self.credential_ref)?;
        }
        if !self.base_url.is_empty() {
            struct_ser.serialize_field("base_url", &self.base_url)?;
        }
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if self.connected {
            struct_ser.serialize_field("connected", &self.connected)?;
        }
        if !self.start_id.is_empty() {
            struct_ser.serialize_field("start_id", &self.start_id)?;
        }
        if let Some(v) = self.start_requested_at.as_ref() {
            struct_ser.serialize_field("start_requested_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for KeptSignIn {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "kind",
            "credential_ref",
            "credentialRef",
            "base_url",
            "baseUrl",
            "state",
            "connected",
            "start_id",
            "startId",
            "start_requested_at",
            "startRequestedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            Kind,
            CredentialRef,
            BaseUrl,
            State,
            Connected,
            StartId,
            StartRequestedAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "kind" => Ok(GeneratedField::Kind),
                            "credentialRef" | "credential_ref" => Ok(GeneratedField::CredentialRef),
                            "baseUrl" | "base_url" => Ok(GeneratedField::BaseUrl),
                            "state" => Ok(GeneratedField::State),
                            "connected" => Ok(GeneratedField::Connected),
                            "startId" | "start_id" => Ok(GeneratedField::StartId),
                            "startRequestedAt" | "start_requested_at" => Ok(GeneratedField::StartRequestedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = KeptSignIn;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.KeptSignIn")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<KeptSignIn, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut kind__ = None;
                let mut credential_ref__ = None;
                let mut base_url__ = None;
                let mut state__ = None;
                let mut connected__ = None;
                let mut start_id__ = None;
                let mut start_requested_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CredentialRef => {
                            if credential_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialRef"));
                            }
                            credential_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BaseUrl => {
                            if base_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("baseUrl"));
                            }
                            base_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Connected => {
                            if connected__.is_some() {
                                return Err(serde::de::Error::duplicate_field("connected"));
                            }
                            connected__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartId => {
                            if start_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startId"));
                            }
                            start_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartRequestedAt => {
                            if start_requested_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startRequestedAt"));
                            }
                            start_requested_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(KeptSignIn {
                    account: account__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    credential_ref: credential_ref__.unwrap_or_default(),
                    base_url: base_url__.unwrap_or_default(),
                    state: state__.unwrap_or_default(),
                    connected: connected__.unwrap_or_default(),
                    start_id: start_id__.unwrap_or_default(),
                    start_requested_at: start_requested_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.KeptSignIn", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAgentPermissionsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.permissions.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListAgentPermissionsResponse", len)?;
        if !self.permissions.is_empty() {
            struct_ser.serialize_field("permissions", &self.permissions)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAgentPermissionsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "permissions",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Permissions,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "permissions" => Ok(GeneratedField::Permissions),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListAgentPermissionsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListAgentPermissionsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAgentPermissionsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut permissions__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Permissions => {
                            if permissions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("permissions"));
                            }
                            permissions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListAgentPermissionsResponse {
                    permissions: permissions__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListAgentPermissionsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAgentProfilesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.profiles.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListAgentProfilesResponse", len)?;
        if !self.profiles.is_empty() {
            struct_ser.serialize_field("profiles", &self.profiles)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAgentProfilesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "profiles",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Profiles,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "profiles" => Ok(GeneratedField::Profiles),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListAgentProfilesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListAgentProfilesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAgentProfilesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut profiles__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Profiles => {
                            if profiles__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profiles"));
                            }
                            profiles__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListAgentProfilesResponse {
                    profiles: profiles__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListAgentProfilesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAgentReplacementsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.available {
            len += 1;
        }
        if self.lock.is_some() {
            len += 1;
        }
        if !self.replacements.is_empty() {
            len += 1;
        }
        if self.verified_state.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListAgentReplacementsResponse", len)?;
        if self.available {
            struct_ser.serialize_field("available", &self.available)?;
        }
        if let Some(v) = self.lock.as_ref() {
            struct_ser.serialize_field("lock", v)?;
        }
        if !self.replacements.is_empty() {
            struct_ser.serialize_field("replacements", &self.replacements)?;
        }
        if let Some(v) = self.verified_state.as_ref() {
            struct_ser.serialize_field("verified_state", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAgentReplacementsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "available",
            "lock",
            "replacements",
            "verified_state",
            "verifiedState",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Available,
            Lock,
            Replacements,
            VerifiedState,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "available" => Ok(GeneratedField::Available),
                            "lock" => Ok(GeneratedField::Lock),
                            "replacements" => Ok(GeneratedField::Replacements),
                            "verifiedState" | "verified_state" => Ok(GeneratedField::VerifiedState),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListAgentReplacementsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListAgentReplacementsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAgentReplacementsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut available__ = None;
                let mut lock__ = None;
                let mut replacements__ = None;
                let mut verified_state__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Available => {
                            if available__.is_some() {
                                return Err(serde::de::Error::duplicate_field("available"));
                            }
                            available__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Lock => {
                            if lock__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lock"));
                            }
                            lock__ = map_.next_value()?;
                        }
                        GeneratedField::Replacements => {
                            if replacements__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replacements"));
                            }
                            replacements__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VerifiedState => {
                            if verified_state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("verifiedState"));
                            }
                            verified_state__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListAgentReplacementsResponse {
                    available: available__.unwrap_or_default(),
                    lock: lock__,
                    replacements: replacements__.unwrap_or_default(),
                    verified_state: verified_state__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListAgentReplacementsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAgentRolesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.roles.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListAgentRolesResponse", len)?;
        if !self.roles.is_empty() {
            struct_ser.serialize_field("roles", &self.roles)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAgentRolesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "roles",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Roles,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "roles" => Ok(GeneratedField::Roles),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListAgentRolesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListAgentRolesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAgentRolesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut roles__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Roles => {
                            if roles__.is_some() {
                                return Err(serde::de::Error::duplicate_field("roles"));
                            }
                            roles__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListAgentRolesResponse {
                    roles: roles__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListAgentRolesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAgentsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.agents.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListAgentsResponse", len)?;
        if !self.agents.is_empty() {
            struct_ser.serialize_field("agents", &self.agents)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAgentsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agents",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Agents,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "agents" => Ok(GeneratedField::Agents),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListAgentsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListAgentsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAgentsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agents__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Agents => {
                            if agents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agents"));
                            }
                            agents__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListAgentsResponse {
                    agents: agents__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListAgentsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListApiKeysResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.keys.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListApiKeysResponse", len)?;
        if !self.keys.is_empty() {
            struct_ser.serialize_field("keys", &self.keys)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListApiKeysResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "keys",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Keys,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "keys" => Ok(GeneratedField::Keys),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListApiKeysResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListApiKeysResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListApiKeysResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut keys__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Keys => {
                            if keys__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keys"));
                            }
                            keys__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListApiKeysResponse {
                    keys: keys__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListApiKeysResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListAutoSwitchAgentsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.agents.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListAutoSwitchAgentsResponse", len)?;
        if !self.agents.is_empty() {
            struct_ser.serialize_field("agents", &self.agents)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListAutoSwitchAgentsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agents",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Agents,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "agents" => Ok(GeneratedField::Agents),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListAutoSwitchAgentsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListAutoSwitchAgentsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListAutoSwitchAgentsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agents__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Agents => {
                            if agents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agents"));
                            }
                            agents__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListAutoSwitchAgentsResponse {
                    agents: agents__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListAutoSwitchAgentsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListModelIssuesResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.issues.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListModelIssuesResponse", len)?;
        if !self.issues.is_empty() {
            struct_ser.serialize_field("issues", &self.issues)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListModelIssuesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "issues",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Issues,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "issues" => Ok(GeneratedField::Issues),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListModelIssuesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListModelIssuesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListModelIssuesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut issues__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Issues => {
                            if issues__.is_some() {
                                return Err(serde::de::Error::duplicate_field("issues"));
                            }
                            issues__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListModelIssuesResponse {
                    issues: issues__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListModelIssuesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListProjectsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.projects.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListProjectsResponse", len)?;
        if !self.projects.is_empty() {
            struct_ser.serialize_field("projects", &self.projects)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListProjectsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "projects",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Projects,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "projects" => Ok(GeneratedField::Projects),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListProjectsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListProjectsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListProjectsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut projects__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Projects => {
                            if projects__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projects"));
                            }
                            projects__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListProjectsResponse {
                    projects: projects__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListProjectsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListProviderAccountsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.accounts.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListProviderAccountsResponse", len)?;
        if !self.accounts.is_empty() {
            struct_ser.serialize_field("accounts", &self.accounts)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListProviderAccountsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "accounts",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Accounts,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "accounts" => Ok(GeneratedField::Accounts),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListProviderAccountsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListProviderAccountsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListProviderAccountsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut accounts__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Accounts => {
                            if accounts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("accounts"));
                            }
                            accounts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListProviderAccountsResponse {
                    accounts: accounts__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListProviderAccountsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListRuntimeImagesResponse {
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
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListRuntimeImagesResponse", len)?;
        if !self.images.is_empty() {
            struct_ser.serialize_field("images", &self.images)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListRuntimeImagesResponse {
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
            type Value = ListRuntimeImagesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListRuntimeImagesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListRuntimeImagesResponse, V::Error>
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
                Ok(ListRuntimeImagesResponse {
                    images: images__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListRuntimeImagesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListSignInsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.sign_ins.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListSignInsResponse", len)?;
        if !self.sign_ins.is_empty() {
            struct_ser.serialize_field("sign_ins", &self.sign_ins)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListSignInsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sign_ins",
            "signIns",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SignIns,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "signIns" | "sign_ins" => Ok(GeneratedField::SignIns),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListSignInsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListSignInsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListSignInsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut sign_ins__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SignIns => {
                            if sign_ins__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signIns"));
                            }
                            sign_ins__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListSignInsResponse {
                    sign_ins: sign_ins__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListSignInsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListTasksResponse {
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
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListTasksResponse", len)?;
        if !self.tasks.is_empty() {
            struct_ser.serialize_field("tasks", &self.tasks)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListTasksResponse {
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
            type Value = ListTasksResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListTasksResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListTasksResponse, V::Error>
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
                Ok(ListTasksResponse {
                    tasks: tasks__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListTasksResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListTeamMembersResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.members.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListTeamMembersResponse", len)?;
        if !self.members.is_empty() {
            struct_ser.serialize_field("members", &self.members)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListTeamMembersResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "members",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Members,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "members" => Ok(GeneratedField::Members),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListTeamMembersResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListTeamMembersResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListTeamMembersResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut members__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Members => {
                            if members__.is_some() {
                                return Err(serde::de::Error::duplicate_field("members"));
                            }
                            members__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListTeamMembersResponse {
                    members: members__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListTeamMembersResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListTeamsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.teams.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListTeamsResponse", len)?;
        if !self.teams.is_empty() {
            struct_ser.serialize_field("teams", &self.teams)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListTeamsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "teams",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Teams,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "teams" => Ok(GeneratedField::Teams),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListTeamsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListTeamsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListTeamsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut teams__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Teams => {
                            if teams__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teams"));
                            }
                            teams__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListTeamsResponse {
                    teams: teams__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListTeamsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ListToolBindingsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.bindings.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ListToolBindingsResponse", len)?;
        if !self.bindings.is_empty() {
            struct_ser.serialize_field("bindings", &self.bindings)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListToolBindingsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "bindings",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Bindings,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "bindings" => Ok(GeneratedField::Bindings),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListToolBindingsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ListToolBindingsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ListToolBindingsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut bindings__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Bindings => {
                            if bindings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("bindings"));
                            }
                            bindings__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListToolBindingsResponse {
                    bindings: bindings__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ListToolBindingsResponse", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for ModelContextMetadata {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.context_window.is_some() {
            len += 1;
        }
        if self.max_context_window.is_some() {
            len += 1;
        }
        if self.auto_compact_token_limit.is_some() {
            len += 1;
        }
        if self.effective_context_window_percent.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ModelContextMetadata", len)?;
        if let Some(v) = self.context_window.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("context_window", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.max_context_window.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("max_context_window", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.auto_compact_token_limit.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("auto_compact_token_limit", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.effective_context_window_percent.as_ref() {
            struct_ser.serialize_field("effective_context_window_percent", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ModelContextMetadata {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "context_window",
            "contextWindow",
            "max_context_window",
            "maxContextWindow",
            "auto_compact_token_limit",
            "autoCompactTokenLimit",
            "effective_context_window_percent",
            "effectiveContextWindowPercent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ContextWindow,
            MaxContextWindow,
            AutoCompactTokenLimit,
            EffectiveContextWindowPercent,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "contextWindow" | "context_window" => Ok(GeneratedField::ContextWindow),
                            "maxContextWindow" | "max_context_window" => Ok(GeneratedField::MaxContextWindow),
                            "autoCompactTokenLimit" | "auto_compact_token_limit" => Ok(GeneratedField::AutoCompactTokenLimit),
                            "effectiveContextWindowPercent" | "effective_context_window_percent" => Ok(GeneratedField::EffectiveContextWindowPercent),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ModelContextMetadata;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ModelContextMetadata")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ModelContextMetadata, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut context_window__ = None;
                let mut max_context_window__ = None;
                let mut auto_compact_token_limit__ = None;
                let mut effective_context_window_percent__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ContextWindow => {
                            if context_window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contextWindow"));
                            }
                            context_window__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::MaxContextWindow => {
                            if max_context_window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxContextWindow"));
                            }
                            max_context_window__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::AutoCompactTokenLimit => {
                            if auto_compact_token_limit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("autoCompactTokenLimit"));
                            }
                            auto_compact_token_limit__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::EffectiveContextWindowPercent => {
                            if effective_context_window_percent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("effectiveContextWindowPercent"));
                            }
                            effective_context_window_percent__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ModelContextMetadata {
                    context_window: context_window__,
                    max_context_window: max_context_window__,
                    auto_compact_token_limit: auto_compact_token_limit__,
                    effective_context_window_percent: effective_context_window_percent__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ModelContextMetadata", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ModelIssue {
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
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if self.since.is_some() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.teams.is_empty() {
            len += 1;
        }
        if !self.agents.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ModelIssue", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if let Some(v) = self.since.as_ref() {
            struct_ser.serialize_field("since", v)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.teams.is_empty() {
            struct_ser.serialize_field("teams", &self.teams)?;
        }
        if !self.agents.is_empty() {
            struct_ser.serialize_field("agents", &self.agents)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ModelIssue {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "account",
            "model",
            "display_name",
            "displayName",
            "reason",
            "since",
            "url",
            "teams",
            "agents",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Account,
            Model,
            DisplayName,
            Reason,
            Since,
            Url,
            Teams,
            Agents,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "account" => Ok(GeneratedField::Account),
                            "model" => Ok(GeneratedField::Model),
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "reason" => Ok(GeneratedField::Reason),
                            "since" => Ok(GeneratedField::Since),
                            "url" => Ok(GeneratedField::Url),
                            "teams" => Ok(GeneratedField::Teams),
                            "agents" => Ok(GeneratedField::Agents),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ModelIssue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ModelIssue")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ModelIssue, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut account__ = None;
                let mut model__ = None;
                let mut display_name__ = None;
                let mut reason__ = None;
                let mut since__ = None;
                let mut url__ = None;
                let mut teams__ = None;
                let mut agents__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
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
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Since => {
                            if since__.is_some() {
                                return Err(serde::de::Error::duplicate_field("since"));
                            }
                            since__ = map_.next_value()?;
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Teams => {
                            if teams__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teams"));
                            }
                            teams__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Agents => {
                            if agents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agents"));
                            }
                            agents__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ModelIssue {
                    id: id__.unwrap_or_default(),
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    since: since__,
                    url: url__.unwrap_or_default(),
                    teams: teams__.unwrap_or_default(),
                    agents: agents__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ModelIssue", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ModelIssueAgent {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ModelIssueAgent", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ModelIssueAgent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "team_id",
            "teamId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            TeamId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ModelIssueAgent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ModelIssueAgent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ModelIssueAgent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut team_id__ = None;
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
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ModelIssueAgent {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ModelIssueAgent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ModelIssueTeam {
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
        if self.inheriting_agents != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ModelIssueTeam", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.inheriting_agents != 0 {
            struct_ser.serialize_field("inheriting_agents", &self.inheriting_agents)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ModelIssueTeam {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "inheriting_agents",
            "inheritingAgents",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            InheritingAgents,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "inheritingAgents" | "inheriting_agents" => Ok(GeneratedField::InheritingAgents),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ModelIssueTeam;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ModelIssueTeam")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ModelIssueTeam, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut inheriting_agents__ = None;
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
                        GeneratedField::InheritingAgents => {
                            if inheriting_agents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("inheritingAgents"));
                            }
                            inheriting_agents__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ModelIssueTeam {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    inheriting_agents: inheriting_agents__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ModelIssueTeam", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PatchTeamRequest {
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
        if self.display_name.is_some() {
            len += 1;
        }
        if self.sharkfin_handle.is_some() {
            len += 1;
        }
        if self.roles_locked.is_some() {
            len += 1;
        }
        if self.memory.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.PatchTeamRequest", len)?;
        if let Some(v) = self.name.as_ref() {
            struct_ser.serialize_field("name", v)?;
        }
        if let Some(v) = self.display_name.as_ref() {
            struct_ser.serialize_field("display_name", v)?;
        }
        if let Some(v) = self.sharkfin_handle.as_ref() {
            struct_ser.serialize_field("sharkfin_handle", v)?;
        }
        if let Some(v) = self.roles_locked.as_ref() {
            struct_ser.serialize_field("roles_locked", v)?;
        }
        if let Some(v) = self.memory.as_ref() {
            struct_ser.serialize_field("memory", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PatchTeamRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "display_name",
            "displayName",
            "sharkfin_handle",
            "sharkfinHandle",
            "roles_locked",
            "rolesLocked",
            "memory",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            DisplayName,
            SharkfinHandle,
            RolesLocked,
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
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "sharkfinHandle" | "sharkfin_handle" => Ok(GeneratedField::SharkfinHandle),
                            "rolesLocked" | "roles_locked" => Ok(GeneratedField::RolesLocked),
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
            type Value = PatchTeamRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.PatchTeamRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PatchTeamRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut display_name__ = None;
                let mut sharkfin_handle__ = None;
                let mut roles_locked__ = None;
                let mut memory__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = map_.next_value()?;
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = map_.next_value()?;
                        }
                        GeneratedField::SharkfinHandle => {
                            if sharkfin_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sharkfinHandle"));
                            }
                            sharkfin_handle__ = map_.next_value()?;
                        }
                        GeneratedField::RolesLocked => {
                            if roles_locked__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rolesLocked"));
                            }
                            roles_locked__ = map_.next_value()?;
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
                Ok(PatchTeamRequest {
                    name: name__,
                    display_name: display_name__,
                    sharkfin_handle: sharkfin_handle__,
                    roles_locked: roles_locked__,
                    memory: memory__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.PatchTeamRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PrincipalDirectory {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.etag.is_empty() {
            len += 1;
        }
        if !self.principals.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.PrincipalDirectory", len)?;
        if !self.etag.is_empty() {
            struct_ser.serialize_field("etag", &self.etag)?;
        }
        if !self.principals.is_empty() {
            struct_ser.serialize_field("principals", &self.principals)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PrincipalDirectory {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "etag",
            "principals",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Etag,
            Principals,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "etag" => Ok(GeneratedField::Etag),
                            "principals" => Ok(GeneratedField::Principals),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PrincipalDirectory;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.PrincipalDirectory")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PrincipalDirectory, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut etag__ = None;
                let mut principals__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Etag => {
                            if etag__.is_some() {
                                return Err(serde::de::Error::duplicate_field("etag"));
                            }
                            etag__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principals => {
                            if principals__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principals"));
                            }
                            principals__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PrincipalDirectory {
                    etag: etag__.unwrap_or_default(),
                    principals: principals__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.PrincipalDirectory", FIELDS, GeneratedVisitor)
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
        if self.model_context.is_some() {
            len += 1;
        }
        if !self.allot_provider.is_empty() {
            len += 1;
        }
        if !self.allot_account.is_empty() {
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
        if let Some(v) = self.model_context.as_ref() {
            struct_ser.serialize_field("model_context", v)?;
        }
        if !self.allot_provider.is_empty() {
            struct_ser.serialize_field("allot_provider", &self.allot_provider)?;
        }
        if !self.allot_account.is_empty() {
            struct_ser.serialize_field("allot_account", &self.allot_account)?;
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
            "model_context",
            "modelContext",
            "allot_provider",
            "allotProvider",
            "allot_account",
            "allotAccount",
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
            ModelContext,
            AllotProvider,
            AllotAccount,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "modelContext" | "model_context" => Ok(GeneratedField::ModelContext),
                            "allotProvider" | "allot_provider" => Ok(GeneratedField::AllotProvider),
                            "allotAccount" | "allot_account" => Ok(GeneratedField::AllotAccount),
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
                let mut model_context__ = None;
                let mut allot_provider__ = None;
                let mut allot_account__ = None;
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
                        GeneratedField::ModelContext => {
                            if model_context__.is_some() {
                                return Err(serde::de::Error::duplicate_field("modelContext"));
                            }
                            model_context__ = map_.next_value()?;
                        }
                        GeneratedField::AllotProvider => {
                            if allot_provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allotProvider"));
                            }
                            allot_provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllotAccount => {
                            if allot_account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allotAccount"));
                            }
                            allot_account__ = Some(map_.next_value()?);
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
                    model_context: model_context__,
                    allot_provider: allot_provider__.unwrap_or_default(),
                    allot_account: allot_account__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProfileRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProfileSpec {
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
        if !self.preset.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if self.settings.is_some() {
            len += 1;
        }
        if !self.canonical_model.is_empty() {
            len += 1;
        }
        if !self.strategy.is_empty() {
            len += 1;
        }
        if self.avoid_cold_start.is_some() {
            len += 1;
        }
        if !self.allowed_accounts.is_empty() {
            len += 1;
        }
        if !self.denied_accounts.is_empty() {
            len += 1;
        }
        if self.allow_overflow.is_some() {
            len += 1;
        }
        if self.auto_switch.is_some() {
            len += 1;
        }
        if !self.updated_by.is_empty() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProfileSpec", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.preset.is_empty() {
            struct_ser.serialize_field("preset", &self.preset)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if let Some(v) = self.settings.as_ref() {
            struct_ser.serialize_field("settings", v)?;
        }
        if !self.canonical_model.is_empty() {
            struct_ser.serialize_field("canonical_model", &self.canonical_model)?;
        }
        if !self.strategy.is_empty() {
            struct_ser.serialize_field("strategy", &self.strategy)?;
        }
        if let Some(v) = self.avoid_cold_start.as_ref() {
            struct_ser.serialize_field("avoid_cold_start", v)?;
        }
        if !self.allowed_accounts.is_empty() {
            struct_ser.serialize_field("allowed_accounts", &self.allowed_accounts)?;
        }
        if !self.denied_accounts.is_empty() {
            struct_ser.serialize_field("denied_accounts", &self.denied_accounts)?;
        }
        if let Some(v) = self.allow_overflow.as_ref() {
            struct_ser.serialize_field("allow_overflow", v)?;
        }
        if let Some(v) = self.auto_switch.as_ref() {
            struct_ser.serialize_field("auto_switch", v)?;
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
impl<'de> serde::Deserialize<'de> for ProfileSpec {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "preset",
            "model",
            "settings",
            "canonical_model",
            "canonicalModel",
            "strategy",
            "avoid_cold_start",
            "avoidColdStart",
            "allowed_accounts",
            "allowedAccounts",
            "denied_accounts",
            "deniedAccounts",
            "allow_overflow",
            "allowOverflow",
            "auto_switch",
            "autoSwitch",
            "updated_by",
            "updatedBy",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            Preset,
            Model,
            Settings,
            CanonicalModel,
            Strategy,
            AvoidColdStart,
            AllowedAccounts,
            DeniedAccounts,
            AllowOverflow,
            AutoSwitch,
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
                            "account" => Ok(GeneratedField::Account),
                            "preset" => Ok(GeneratedField::Preset),
                            "model" => Ok(GeneratedField::Model),
                            "settings" => Ok(GeneratedField::Settings),
                            "canonicalModel" | "canonical_model" => Ok(GeneratedField::CanonicalModel),
                            "strategy" => Ok(GeneratedField::Strategy),
                            "avoidColdStart" | "avoid_cold_start" => Ok(GeneratedField::AvoidColdStart),
                            "allowedAccounts" | "allowed_accounts" => Ok(GeneratedField::AllowedAccounts),
                            "deniedAccounts" | "denied_accounts" => Ok(GeneratedField::DeniedAccounts),
                            "allowOverflow" | "allow_overflow" => Ok(GeneratedField::AllowOverflow),
                            "autoSwitch" | "auto_switch" => Ok(GeneratedField::AutoSwitch),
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
            type Value = ProfileSpec;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProfileSpec")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProfileSpec, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut preset__ = None;
                let mut model__ = None;
                let mut settings__ = None;
                let mut canonical_model__ = None;
                let mut strategy__ = None;
                let mut avoid_cold_start__ = None;
                let mut allowed_accounts__ = None;
                let mut denied_accounts__ = None;
                let mut allow_overflow__ = None;
                let mut auto_switch__ = None;
                let mut updated_by__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Preset => {
                            if preset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preset"));
                            }
                            preset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Settings => {
                            if settings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("settings"));
                            }
                            settings__ = map_.next_value()?;
                        }
                        GeneratedField::CanonicalModel => {
                            if canonical_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canonicalModel"));
                            }
                            canonical_model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Strategy => {
                            if strategy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("strategy"));
                            }
                            strategy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AvoidColdStart => {
                            if avoid_cold_start__.is_some() {
                                return Err(serde::de::Error::duplicate_field("avoidColdStart"));
                            }
                            avoid_cold_start__ = map_.next_value()?;
                        }
                        GeneratedField::AllowedAccounts => {
                            if allowed_accounts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowedAccounts"));
                            }
                            allowed_accounts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DeniedAccounts => {
                            if denied_accounts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deniedAccounts"));
                            }
                            denied_accounts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllowOverflow => {
                            if allow_overflow__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowOverflow"));
                            }
                            allow_overflow__ = map_.next_value()?;
                        }
                        GeneratedField::AutoSwitch => {
                            if auto_switch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("autoSwitch"));
                            }
                            auto_switch__ = map_.next_value()?;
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
                Ok(ProfileSpec {
                    account: account__.unwrap_or_default(),
                    preset: preset__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    settings: settings__,
                    canonical_model: canonical_model__.unwrap_or_default(),
                    strategy: strategy__.unwrap_or_default(),
                    avoid_cold_start: avoid_cold_start__,
                    allowed_accounts: allowed_accounts__.unwrap_or_default(),
                    denied_accounts: denied_accounts__.unwrap_or_default(),
                    allow_overflow: allow_overflow__,
                    auto_switch: auto_switch__,
                    updated_by: updated_by__.unwrap_or_default(),
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProfileSpec", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProjectRecord {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.memory.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProjectRecord", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.memory.is_empty() {
            struct_ser.serialize_field("memory", &self.memory)?;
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
impl<'de> serde::Deserialize<'de> for ProjectRecord {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "ID",
            "name",
            "Name",
            "team_id",
            "TeamID",
            "memory",
            "created_at",
            "CreatedAt",
            "updated_at",
            "UpdatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            TeamId,
            Memory,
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
                            "ID" | "id" => Ok(GeneratedField::Id),
                            "Name" | "name" => Ok(GeneratedField::Name),
                            "TeamID" | "team_id" => Ok(GeneratedField::TeamId),
                            "memory" => Ok(GeneratedField::Memory),
                            "CreatedAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "UpdatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProjectRecord;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProjectRecord")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProjectRecord, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut team_id__ = None;
                let mut memory__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ID"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("TeamID"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Memory => {
                            if memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memory"));
                            }
                            memory__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("CreatedAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("UpdatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProjectRecord {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    memory: memory__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProjectRecord", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProviderAccount {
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
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.base_url.is_empty() {
            len += 1;
        }
        if !self.credential_ref.is_empty() {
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
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.tier.is_empty() {
            len += 1;
        }
        if self.routable {
            len += 1;
        }
        if !self.allot_provider.is_empty() {
            len += 1;
        }
        if !self.allot_account.is_empty() {
            len += 1;
        }
        if !self.keeper.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProviderAccount", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.base_url.is_empty() {
            struct_ser.serialize_field("base_url", &self.base_url)?;
        }
        if !self.credential_ref.is_empty() {
            struct_ser.serialize_field("credential_ref", &self.credential_ref)?;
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
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.tier.is_empty() {
            struct_ser.serialize_field("tier", &self.tier)?;
        }
        if self.routable {
            struct_ser.serialize_field("routable", &self.routable)?;
        }
        if !self.allot_provider.is_empty() {
            struct_ser.serialize_field("allot_provider", &self.allot_provider)?;
        }
        if !self.allot_account.is_empty() {
            struct_ser.serialize_field("allot_account", &self.allot_account)?;
        }
        if !self.keeper.is_empty() {
            struct_ser.serialize_field("keeper", &self.keeper)?;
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
impl<'de> serde::Deserialize<'de> for ProviderAccount {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "kind",
            "base_url",
            "baseUrl",
            "credential_ref",
            "credentialRef",
            "runtime",
            "harness",
            "provider",
            "description",
            "tier",
            "routable",
            "allot_provider",
            "allotProvider",
            "allot_account",
            "allotAccount",
            "keeper",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Kind,
            BaseUrl,
            CredentialRef,
            Runtime,
            Harness,
            Provider,
            Description,
            Tier,
            Routable,
            AllotProvider,
            AllotAccount,
            Keeper,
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
                            "name" => Ok(GeneratedField::Name),
                            "kind" => Ok(GeneratedField::Kind),
                            "baseUrl" | "base_url" => Ok(GeneratedField::BaseUrl),
                            "credentialRef" | "credential_ref" => Ok(GeneratedField::CredentialRef),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "harness" => Ok(GeneratedField::Harness),
                            "provider" => Ok(GeneratedField::Provider),
                            "description" => Ok(GeneratedField::Description),
                            "tier" => Ok(GeneratedField::Tier),
                            "routable" => Ok(GeneratedField::Routable),
                            "allotProvider" | "allot_provider" => Ok(GeneratedField::AllotProvider),
                            "allotAccount" | "allot_account" => Ok(GeneratedField::AllotAccount),
                            "keeper" => Ok(GeneratedField::Keeper),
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
            type Value = ProviderAccount;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProviderAccount")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProviderAccount, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut kind__ = None;
                let mut base_url__ = None;
                let mut credential_ref__ = None;
                let mut runtime__ = None;
                let mut harness__ = None;
                let mut provider__ = None;
                let mut description__ = None;
                let mut tier__ = None;
                let mut routable__ = None;
                let mut allot_provider__ = None;
                let mut allot_account__ = None;
                let mut keeper__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tier => {
                            if tier__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tier"));
                            }
                            tier__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Routable => {
                            if routable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("routable"));
                            }
                            routable__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllotProvider => {
                            if allot_provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allotProvider"));
                            }
                            allot_provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllotAccount => {
                            if allot_account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allotAccount"));
                            }
                            allot_account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Keeper => {
                            if keeper__.is_some() {
                                return Err(serde::de::Error::duplicate_field("keeper"));
                            }
                            keeper__ = Some(map_.next_value()?);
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
                Ok(ProviderAccount {
                    name: name__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    base_url: base_url__.unwrap_or_default(),
                    credential_ref: credential_ref__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    harness: harness__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    tier: tier__.unwrap_or_default(),
                    routable: routable__.unwrap_or_default(),
                    allot_provider: allot_provider__.unwrap_or_default(),
                    allot_account: allot_account__.unwrap_or_default(),
                    keeper: keeper__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProviderAccount", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisionedAgent {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.lead_id.is_empty() {
            len += 1;
        }
        if !self.project.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProvisionedAgent", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.lead_id.is_empty() {
            struct_ser.serialize_field("lead_id", &self.lead_id)?;
        }
        if !self.project.is_empty() {
            struct_ser.serialize_field("project", &self.project)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProvisionedAgent {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "team_id",
            "teamId",
            "model",
            "runtime",
            "provider",
            "lead_id",
            "leadId",
            "project",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            TeamId,
            Model,
            Runtime,
            Provider,
            LeadId,
            Project,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "model" => Ok(GeneratedField::Model),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "provider" => Ok(GeneratedField::Provider),
                            "leadId" | "lead_id" => Ok(GeneratedField::LeadId),
                            "project" => Ok(GeneratedField::Project),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisionedAgent;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProvisionedAgent")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisionedAgent, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut team_id__ = None;
                let mut model__ = None;
                let mut runtime__ = None;
                let mut provider__ = None;
                let mut lead_id__ = None;
                let mut project__ = None;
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
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeadId => {
                            if lead_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leadId"));
                            }
                            lead_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProvisionedAgent {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    lead_id: lead_id__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProvisionedAgent", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisionedBasePrompt {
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
        if self.priority != 0 {
            len += 1;
        }
        if !self.content.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProvisionedBasePrompt", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if self.priority != 0 {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.content.is_empty() {
            struct_ser.serialize_field("content", &self.content)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProvisionedBasePrompt {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "priority",
            "content",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            Priority,
            Content,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "priority" => Ok(GeneratedField::Priority),
                            "content" => Ok(GeneratedField::Content),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisionedBasePrompt;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProvisionedBasePrompt")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisionedBasePrompt, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut priority__ = None;
                let mut content__ = None;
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
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Content => {
                            if content__.is_some() {
                                return Err(serde::de::Error::duplicate_field("content"));
                            }
                            content__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProvisionedBasePrompt {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    priority: priority__.unwrap_or_default(),
                    content: content__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProvisionedBasePrompt", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisionedDocument {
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
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.content.is_empty() {
            len += 1;
        }
        if !self.role_id.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.author_id.is_empty() {
            len += 1;
        }
        if !self.updated_by.is_empty() {
            len += 1;
        }
        if !self.load.is_empty() {
            len += 1;
        }
        if !self.given_by.is_empty() {
            len += 1;
        }
        if !self.promoted_from.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProvisionedDocument", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.content.is_empty() {
            struct_ser.serialize_field("content", &self.content)?;
        }
        if !self.role_id.is_empty() {
            struct_ser.serialize_field("role_id", &self.role_id)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.author_id.is_empty() {
            struct_ser.serialize_field("author_id", &self.author_id)?;
        }
        if !self.updated_by.is_empty() {
            struct_ser.serialize_field("updated_by", &self.updated_by)?;
        }
        if !self.load.is_empty() {
            struct_ser.serialize_field("load", &self.load)?;
        }
        if !self.given_by.is_empty() {
            struct_ser.serialize_field("given_by", &self.given_by)?;
        }
        if !self.promoted_from.is_empty() {
            struct_ser.serialize_field("promoted_from", &self.promoted_from)?;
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
impl<'de> serde::Deserialize<'de> for ProvisionedDocument {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "ID",
            "kind",
            "Kind",
            "title",
            "Title",
            "content",
            "Content",
            "role_id",
            "RoleID",
            "agent_id",
            "AgentID",
            "team_id",
            "TeamID",
            "project_id",
            "ProjectID",
            "author_id",
            "AuthorID",
            "updated_by",
            "UpdatedBy",
            "load",
            "Load",
            "given_by",
            "GivenBy",
            "promoted_from",
            "PromotedFrom",
            "created_at",
            "CreatedAt",
            "updated_at",
            "UpdatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Kind,
            Title,
            Content,
            RoleId,
            AgentId,
            TeamId,
            ProjectId,
            AuthorId,
            UpdatedBy,
            Load,
            GivenBy,
            PromotedFrom,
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
                            "ID" | "id" => Ok(GeneratedField::Id),
                            "Kind" | "kind" => Ok(GeneratedField::Kind),
                            "Title" | "title" => Ok(GeneratedField::Title),
                            "Content" | "content" => Ok(GeneratedField::Content),
                            "RoleID" | "role_id" => Ok(GeneratedField::RoleId),
                            "AgentID" | "agent_id" => Ok(GeneratedField::AgentId),
                            "TeamID" | "team_id" => Ok(GeneratedField::TeamId),
                            "ProjectID" | "project_id" => Ok(GeneratedField::ProjectId),
                            "AuthorID" | "author_id" => Ok(GeneratedField::AuthorId),
                            "UpdatedBy" | "updated_by" => Ok(GeneratedField::UpdatedBy),
                            "Load" | "load" => Ok(GeneratedField::Load),
                            "GivenBy" | "given_by" => Ok(GeneratedField::GivenBy),
                            "PromotedFrom" | "promoted_from" => Ok(GeneratedField::PromotedFrom),
                            "CreatedAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "UpdatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisionedDocument;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProvisionedDocument")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisionedDocument, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut kind__ = None;
                let mut title__ = None;
                let mut content__ = None;
                let mut role_id__ = None;
                let mut agent_id__ = None;
                let mut team_id__ = None;
                let mut project_id__ = None;
                let mut author_id__ = None;
                let mut updated_by__ = None;
                let mut load__ = None;
                let mut given_by__ = None;
                let mut promoted_from__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ID"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Content => {
                            if content__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Content"));
                            }
                            content__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RoleId => {
                            if role_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("RoleID"));
                            }
                            role_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("AgentID"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("TeamID"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ProjectID"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AuthorId => {
                            if author_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("AuthorID"));
                            }
                            author_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdatedBy => {
                            if updated_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("UpdatedBy"));
                            }
                            updated_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Load => {
                            if load__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Load"));
                            }
                            load__ = Some(map_.next_value()?);
                        }
                        GeneratedField::GivenBy => {
                            if given_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("GivenBy"));
                            }
                            given_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PromotedFrom => {
                            if promoted_from__.is_some() {
                                return Err(serde::de::Error::duplicate_field("PromotedFrom"));
                            }
                            promoted_from__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("CreatedAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("UpdatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProvisionedDocument {
                    id: id__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    content: content__.unwrap_or_default(),
                    role_id: role_id__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    author_id: author_id__.unwrap_or_default(),
                    updated_by: updated_by__.unwrap_or_default(),
                    load: load__.unwrap_or_default(),
                    given_by: given_by__.unwrap_or_default(),
                    promoted_from: promoted_from__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProvisionedDocument", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisionedReferenceCounts {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.org != 0 {
            len += 1;
        }
        if self.team != 0 {
            len += 1;
        }
        if self.project != 0 {
            len += 1;
        }
        if self.memory != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProvisionedReferenceCounts", len)?;
        if self.org != 0 {
            struct_ser.serialize_field("org", &self.org)?;
        }
        if self.team != 0 {
            struct_ser.serialize_field("team", &self.team)?;
        }
        if self.project != 0 {
            struct_ser.serialize_field("project", &self.project)?;
        }
        if self.memory != 0 {
            struct_ser.serialize_field("memory", &self.memory)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProvisionedReferenceCounts {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "org",
            "team",
            "project",
            "memory",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Org,
            Team,
            Project,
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
                            "org" => Ok(GeneratedField::Org),
                            "team" => Ok(GeneratedField::Team),
                            "project" => Ok(GeneratedField::Project),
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
            type Value = ProvisionedReferenceCounts;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProvisionedReferenceCounts")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisionedReferenceCounts, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut org__ = None;
                let mut team__ = None;
                let mut project__ = None;
                let mut memory__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Org => {
                            if org__.is_some() {
                                return Err(serde::de::Error::duplicate_field("org"));
                            }
                            org__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Team => {
                            if team__.is_some() {
                                return Err(serde::de::Error::duplicate_field("team"));
                            }
                            team__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Memory => {
                            if memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memory"));
                            }
                            memory__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProvisionedReferenceCounts {
                    org: org__.unwrap_or_default(),
                    team: team__.unwrap_or_default(),
                    project: project__.unwrap_or_default(),
                    memory: memory__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProvisionedReferenceCounts", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisionedRole {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.role.is_empty() {
            len += 1;
        }
        if !self.documents.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProvisionedRole", len)?;
        if !self.role.is_empty() {
            struct_ser.serialize_field("role", &self.role)?;
        }
        if !self.documents.is_empty() {
            struct_ser.serialize_field("documents", &self.documents)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProvisionedRole {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "role",
            "documents",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Role,
            Documents,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "role" => Ok(GeneratedField::Role),
                            "documents" => Ok(GeneratedField::Documents),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisionedRole;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProvisionedRole")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisionedRole, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut role__ = None;
                let mut documents__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Role => {
                            if role__.is_some() {
                                return Err(serde::de::Error::duplicate_field("role"));
                            }
                            role__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Documents => {
                            if documents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("documents"));
                            }
                            documents__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProvisionedRole {
                    role: role__.unwrap_or_default(),
                    documents: documents__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProvisionedRole", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisionedRoleGroup {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.priority != 0 {
            len += 1;
        }
        if !self.chain.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProvisionedRoleGroup", len)?;
        if self.priority != 0 {
            struct_ser.serialize_field("priority", &self.priority)?;
        }
        if !self.chain.is_empty() {
            struct_ser.serialize_field("chain", &self.chain)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProvisionedRoleGroup {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "priority",
            "chain",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Priority,
            Chain,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "priority" => Ok(GeneratedField::Priority),
                            "chain" => Ok(GeneratedField::Chain),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisionedRoleGroup;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProvisionedRoleGroup")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisionedRoleGroup, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut priority__ = None;
                let mut chain__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Priority => {
                            if priority__.is_some() {
                                return Err(serde::de::Error::duplicate_field("priority"));
                            }
                            priority__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Chain => {
                            if chain__.is_some() {
                                return Err(serde::de::Error::duplicate_field("chain"));
                            }
                            chain__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProvisionedRoleGroup {
                    priority: priority__.unwrap_or_default(),
                    chain: chain__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProvisionedRoleGroup", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisioningResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.agent.is_some() {
            len += 1;
        }
        if self.current_assignment.is_some() {
            len += 1;
        }
        if !self.base_prompts.is_empty() {
            len += 1;
        }
        if !self.roles.is_empty() {
            len += 1;
        }
        if !self.org_memory.is_empty() {
            len += 1;
        }
        if !self.team_memory.is_empty() {
            len += 1;
        }
        if !self.project_memory.is_empty() {
            len += 1;
        }
        if !self.memory.is_empty() {
            len += 1;
        }
        if self.reference_counts.is_some() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.tier.is_empty() {
            len += 1;
        }
        if self.context_window != 0 {
            len += 1;
        }
        if self.memory_budget_tokens != 0 {
            len += 1;
        }
        if self.memory_tokens != 0 {
            len += 1;
        }
        if !self.scaffold_dropped.is_empty() {
            len += 1;
        }
        if self.profile.is_some() {
            len += 1;
        }
        if self.handoff.is_some() {
            len += 1;
        }
        if !self.shutdown_handoff_prompt.is_empty() {
            len += 1;
        }
        if !self.tool_bindings.is_empty() {
            len += 1;
        }
        if self.wakeable.is_some() {
            len += 1;
        }
        if !self.wake_blocker.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ProvisioningResponse", len)?;
        if let Some(v) = self.agent.as_ref() {
            struct_ser.serialize_field("agent", v)?;
        }
        if let Some(v) = self.current_assignment.as_ref() {
            struct_ser.serialize_field("current_assignment", v)?;
        }
        if !self.base_prompts.is_empty() {
            struct_ser.serialize_field("base_prompts", &self.base_prompts)?;
        }
        if !self.roles.is_empty() {
            struct_ser.serialize_field("roles", &self.roles)?;
        }
        if !self.org_memory.is_empty() {
            struct_ser.serialize_field("org_memory", &self.org_memory)?;
        }
        if !self.team_memory.is_empty() {
            struct_ser.serialize_field("team_memory", &self.team_memory)?;
        }
        if !self.project_memory.is_empty() {
            struct_ser.serialize_field("project_memory", &self.project_memory)?;
        }
        if !self.memory.is_empty() {
            struct_ser.serialize_field("memory", &self.memory)?;
        }
        if let Some(v) = self.reference_counts.as_ref() {
            struct_ser.serialize_field("reference_counts", v)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.tier.is_empty() {
            struct_ser.serialize_field("tier", &self.tier)?;
        }
        if self.context_window != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("context_window", ToString::to_string(&self.context_window).as_str())?;
        }
        if self.memory_budget_tokens != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("memory_budget_tokens", ToString::to_string(&self.memory_budget_tokens).as_str())?;
        }
        if self.memory_tokens != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("memory_tokens", ToString::to_string(&self.memory_tokens).as_str())?;
        }
        if !self.scaffold_dropped.is_empty() {
            struct_ser.serialize_field("scaffold_dropped", &self.scaffold_dropped)?;
        }
        if let Some(v) = self.profile.as_ref() {
            struct_ser.serialize_field("profile", v)?;
        }
        if let Some(v) = self.handoff.as_ref() {
            struct_ser.serialize_field("handoff", v)?;
        }
        if !self.shutdown_handoff_prompt.is_empty() {
            struct_ser.serialize_field("shutdown_handoff_prompt", &self.shutdown_handoff_prompt)?;
        }
        if !self.tool_bindings.is_empty() {
            struct_ser.serialize_field("tool_bindings", &self.tool_bindings)?;
        }
        if let Some(v) = self.wakeable.as_ref() {
            struct_ser.serialize_field("wakeable", v)?;
        }
        if !self.wake_blocker.is_empty() {
            struct_ser.serialize_field("wake_blocker", &self.wake_blocker)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProvisioningResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent",
            "current_assignment",
            "currentAssignment",
            "base_prompts",
            "basePrompts",
            "roles",
            "org_memory",
            "orgMemory",
            "team_memory",
            "teamMemory",
            "project_memory",
            "projectMemory",
            "memory",
            "reference_counts",
            "referenceCounts",
            "model",
            "tier",
            "context_window",
            "contextWindow",
            "memory_budget_tokens",
            "memoryBudgetTokens",
            "memory_tokens",
            "memoryTokens",
            "scaffold_dropped",
            "scaffoldDropped",
            "profile",
            "handoff",
            "shutdown_handoff_prompt",
            "shutdownHandoffPrompt",
            "tool_bindings",
            "toolBindings",
            "wakeable",
            "wake_blocker",
            "wakeBlocker",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Agent,
            CurrentAssignment,
            BasePrompts,
            Roles,
            OrgMemory,
            TeamMemory,
            ProjectMemory,
            Memory,
            ReferenceCounts,
            Model,
            Tier,
            ContextWindow,
            MemoryBudgetTokens,
            MemoryTokens,
            ScaffoldDropped,
            Profile,
            Handoff,
            ShutdownHandoffPrompt,
            ToolBindings,
            Wakeable,
            WakeBlocker,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "agent" => Ok(GeneratedField::Agent),
                            "currentAssignment" | "current_assignment" => Ok(GeneratedField::CurrentAssignment),
                            "basePrompts" | "base_prompts" => Ok(GeneratedField::BasePrompts),
                            "roles" => Ok(GeneratedField::Roles),
                            "orgMemory" | "org_memory" => Ok(GeneratedField::OrgMemory),
                            "teamMemory" | "team_memory" => Ok(GeneratedField::TeamMemory),
                            "projectMemory" | "project_memory" => Ok(GeneratedField::ProjectMemory),
                            "memory" => Ok(GeneratedField::Memory),
                            "referenceCounts" | "reference_counts" => Ok(GeneratedField::ReferenceCounts),
                            "model" => Ok(GeneratedField::Model),
                            "tier" => Ok(GeneratedField::Tier),
                            "contextWindow" | "context_window" => Ok(GeneratedField::ContextWindow),
                            "memoryBudgetTokens" | "memory_budget_tokens" => Ok(GeneratedField::MemoryBudgetTokens),
                            "memoryTokens" | "memory_tokens" => Ok(GeneratedField::MemoryTokens),
                            "scaffoldDropped" | "scaffold_dropped" => Ok(GeneratedField::ScaffoldDropped),
                            "profile" => Ok(GeneratedField::Profile),
                            "handoff" => Ok(GeneratedField::Handoff),
                            "shutdownHandoffPrompt" | "shutdown_handoff_prompt" => Ok(GeneratedField::ShutdownHandoffPrompt),
                            "toolBindings" | "tool_bindings" => Ok(GeneratedField::ToolBindings),
                            "wakeable" => Ok(GeneratedField::Wakeable),
                            "wakeBlocker" | "wake_blocker" => Ok(GeneratedField::WakeBlocker),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisioningResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ProvisioningResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisioningResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent__ = None;
                let mut current_assignment__ = None;
                let mut base_prompts__ = None;
                let mut roles__ = None;
                let mut org_memory__ = None;
                let mut team_memory__ = None;
                let mut project_memory__ = None;
                let mut memory__ = None;
                let mut reference_counts__ = None;
                let mut model__ = None;
                let mut tier__ = None;
                let mut context_window__ = None;
                let mut memory_budget_tokens__ = None;
                let mut memory_tokens__ = None;
                let mut scaffold_dropped__ = None;
                let mut profile__ = None;
                let mut handoff__ = None;
                let mut shutdown_handoff_prompt__ = None;
                let mut tool_bindings__ = None;
                let mut wakeable__ = None;
                let mut wake_blocker__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Agent => {
                            if agent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agent"));
                            }
                            agent__ = map_.next_value()?;
                        }
                        GeneratedField::CurrentAssignment => {
                            if current_assignment__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentAssignment"));
                            }
                            current_assignment__ = map_.next_value()?;
                        }
                        GeneratedField::BasePrompts => {
                            if base_prompts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("basePrompts"));
                            }
                            base_prompts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Roles => {
                            if roles__.is_some() {
                                return Err(serde::de::Error::duplicate_field("roles"));
                            }
                            roles__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OrgMemory => {
                            if org_memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("orgMemory"));
                            }
                            org_memory__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamMemory => {
                            if team_memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamMemory"));
                            }
                            team_memory__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ProjectMemory => {
                            if project_memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectMemory"));
                            }
                            project_memory__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Memory => {
                            if memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memory"));
                            }
                            memory__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ReferenceCounts => {
                            if reference_counts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("referenceCounts"));
                            }
                            reference_counts__ = map_.next_value()?;
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tier => {
                            if tier__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tier"));
                            }
                            tier__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ContextWindow => {
                            if context_window__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contextWindow"));
                            }
                            context_window__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MemoryBudgetTokens => {
                            if memory_budget_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memoryBudgetTokens"));
                            }
                            memory_budget_tokens__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MemoryTokens => {
                            if memory_tokens__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memoryTokens"));
                            }
                            memory_tokens__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ScaffoldDropped => {
                            if scaffold_dropped__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scaffoldDropped"));
                            }
                            scaffold_dropped__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Profile => {
                            if profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profile"));
                            }
                            profile__ = map_.next_value()?;
                        }
                        GeneratedField::Handoff => {
                            if handoff__.is_some() {
                                return Err(serde::de::Error::duplicate_field("handoff"));
                            }
                            handoff__ = map_.next_value()?;
                        }
                        GeneratedField::ShutdownHandoffPrompt => {
                            if shutdown_handoff_prompt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shutdownHandoffPrompt"));
                            }
                            shutdown_handoff_prompt__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToolBindings => {
                            if tool_bindings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolBindings"));
                            }
                            tool_bindings__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Wakeable => {
                            if wakeable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("wakeable"));
                            }
                            wakeable__ = map_.next_value()?;
                        }
                        GeneratedField::WakeBlocker => {
                            if wake_blocker__.is_some() {
                                return Err(serde::de::Error::duplicate_field("wakeBlocker"));
                            }
                            wake_blocker__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProvisioningResponse {
                    agent: agent__,
                    current_assignment: current_assignment__,
                    base_prompts: base_prompts__.unwrap_or_default(),
                    roles: roles__.unwrap_or_default(),
                    org_memory: org_memory__.unwrap_or_default(),
                    team_memory: team_memory__.unwrap_or_default(),
                    project_memory: project_memory__.unwrap_or_default(),
                    memory: memory__.unwrap_or_default(),
                    reference_counts: reference_counts__,
                    model: model__.unwrap_or_default(),
                    tier: tier__.unwrap_or_default(),
                    context_window: context_window__.unwrap_or_default(),
                    memory_budget_tokens: memory_budget_tokens__.unwrap_or_default(),
                    memory_tokens: memory_tokens__.unwrap_or_default(),
                    scaffold_dropped: scaffold_dropped__.unwrap_or_default(),
                    profile: profile__,
                    handoff: handoff__,
                    shutdown_handoff_prompt: shutdown_handoff_prompt__.unwrap_or_default(),
                    tool_bindings: tool_bindings__.unwrap_or_default(),
                    wakeable: wakeable__,
                    wake_blocker: wake_blocker__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ProvisioningResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PutCatalogModelsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.models.is_empty() {
            len += 1;
        }
        if self.complete {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.PutCatalogModelsRequest", len)?;
        if !self.models.is_empty() {
            struct_ser.serialize_field("models", &self.models)?;
        }
        if self.complete {
            struct_ser.serialize_field("complete", &self.complete)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PutCatalogModelsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "models",
            "complete",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Models,
            Complete,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "models" => Ok(GeneratedField::Models),
                            "complete" => Ok(GeneratedField::Complete),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PutCatalogModelsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.PutCatalogModelsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PutCatalogModelsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut models__ = None;
                let mut complete__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Models => {
                            if models__.is_some() {
                                return Err(serde::de::Error::duplicate_field("models"));
                            }
                            models__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Complete => {
                            if complete__.is_some() {
                                return Err(serde::de::Error::duplicate_field("complete"));
                            }
                            complete__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PutCatalogModelsRequest {
                    models: models__.unwrap_or_default(),
                    complete: complete__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.PutCatalogModelsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PutHandoffRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.content.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.PutHandoffRequest", len)?;
        if !self.content.is_empty() {
            struct_ser.serialize_field("content", &self.content)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PutHandoffRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "content",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Content,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "content" => Ok(GeneratedField::Content),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PutHandoffRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.PutHandoffRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PutHandoffRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut content__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Content => {
                            if content__.is_some() {
                                return Err(serde::de::Error::duplicate_field("content"));
                            }
                            content__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PutHandoffRequest {
                    content: content__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.PutHandoffRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PutProfileRequest {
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
        if !self.preset.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if self.settings.is_some() {
            len += 1;
        }
        if !self.canonical_model.is_empty() {
            len += 1;
        }
        if !self.strategy.is_empty() {
            len += 1;
        }
        if self.avoid_cold_start.is_some() {
            len += 1;
        }
        if !self.allowed_accounts.is_empty() {
            len += 1;
        }
        if !self.denied_accounts.is_empty() {
            len += 1;
        }
        if self.allow_overflow.is_some() {
            len += 1;
        }
        if self.auto_switch.is_some() {
            len += 1;
        }
        if self.apply_immediately {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.PutProfileRequest", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.preset.is_empty() {
            struct_ser.serialize_field("preset", &self.preset)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if let Some(v) = self.settings.as_ref() {
            struct_ser.serialize_field("settings", v)?;
        }
        if !self.canonical_model.is_empty() {
            struct_ser.serialize_field("canonical_model", &self.canonical_model)?;
        }
        if !self.strategy.is_empty() {
            struct_ser.serialize_field("strategy", &self.strategy)?;
        }
        if let Some(v) = self.avoid_cold_start.as_ref() {
            struct_ser.serialize_field("avoid_cold_start", v)?;
        }
        if !self.allowed_accounts.is_empty() {
            struct_ser.serialize_field("allowed_accounts", &self.allowed_accounts)?;
        }
        if !self.denied_accounts.is_empty() {
            struct_ser.serialize_field("denied_accounts", &self.denied_accounts)?;
        }
        if let Some(v) = self.allow_overflow.as_ref() {
            struct_ser.serialize_field("allow_overflow", v)?;
        }
        if let Some(v) = self.auto_switch.as_ref() {
            struct_ser.serialize_field("auto_switch", v)?;
        }
        if self.apply_immediately {
            struct_ser.serialize_field("apply_immediately", &self.apply_immediately)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PutProfileRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "preset",
            "model",
            "settings",
            "canonical_model",
            "canonicalModel",
            "strategy",
            "avoid_cold_start",
            "avoidColdStart",
            "allowed_accounts",
            "allowedAccounts",
            "denied_accounts",
            "deniedAccounts",
            "allow_overflow",
            "allowOverflow",
            "auto_switch",
            "autoSwitch",
            "apply_immediately",
            "applyImmediately",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            Preset,
            Model,
            Settings,
            CanonicalModel,
            Strategy,
            AvoidColdStart,
            AllowedAccounts,
            DeniedAccounts,
            AllowOverflow,
            AutoSwitch,
            ApplyImmediately,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "preset" => Ok(GeneratedField::Preset),
                            "model" => Ok(GeneratedField::Model),
                            "settings" => Ok(GeneratedField::Settings),
                            "canonicalModel" | "canonical_model" => Ok(GeneratedField::CanonicalModel),
                            "strategy" => Ok(GeneratedField::Strategy),
                            "avoidColdStart" | "avoid_cold_start" => Ok(GeneratedField::AvoidColdStart),
                            "allowedAccounts" | "allowed_accounts" => Ok(GeneratedField::AllowedAccounts),
                            "deniedAccounts" | "denied_accounts" => Ok(GeneratedField::DeniedAccounts),
                            "allowOverflow" | "allow_overflow" => Ok(GeneratedField::AllowOverflow),
                            "autoSwitch" | "auto_switch" => Ok(GeneratedField::AutoSwitch),
                            "applyImmediately" | "apply_immediately" => Ok(GeneratedField::ApplyImmediately),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PutProfileRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.PutProfileRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PutProfileRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut preset__ = None;
                let mut model__ = None;
                let mut settings__ = None;
                let mut canonical_model__ = None;
                let mut strategy__ = None;
                let mut avoid_cold_start__ = None;
                let mut allowed_accounts__ = None;
                let mut denied_accounts__ = None;
                let mut allow_overflow__ = None;
                let mut auto_switch__ = None;
                let mut apply_immediately__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Preset => {
                            if preset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preset"));
                            }
                            preset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Settings => {
                            if settings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("settings"));
                            }
                            settings__ = map_.next_value()?;
                        }
                        GeneratedField::CanonicalModel => {
                            if canonical_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canonicalModel"));
                            }
                            canonical_model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Strategy => {
                            if strategy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("strategy"));
                            }
                            strategy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AvoidColdStart => {
                            if avoid_cold_start__.is_some() {
                                return Err(serde::de::Error::duplicate_field("avoidColdStart"));
                            }
                            avoid_cold_start__ = map_.next_value()?;
                        }
                        GeneratedField::AllowedAccounts => {
                            if allowed_accounts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowedAccounts"));
                            }
                            allowed_accounts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DeniedAccounts => {
                            if denied_accounts__.is_some() {
                                return Err(serde::de::Error::duplicate_field("deniedAccounts"));
                            }
                            denied_accounts__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AllowOverflow => {
                            if allow_overflow__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allowOverflow"));
                            }
                            allow_overflow__ = map_.next_value()?;
                        }
                        GeneratedField::AutoSwitch => {
                            if auto_switch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("autoSwitch"));
                            }
                            auto_switch__ = map_.next_value()?;
                        }
                        GeneratedField::ApplyImmediately => {
                            if apply_immediately__.is_some() {
                                return Err(serde::de::Error::duplicate_field("applyImmediately"));
                            }
                            apply_immediately__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PutProfileRequest {
                    account: account__.unwrap_or_default(),
                    preset: preset__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    settings: settings__,
                    canonical_model: canonical_model__.unwrap_or_default(),
                    strategy: strategy__.unwrap_or_default(),
                    avoid_cold_start: avoid_cold_start__,
                    allowed_accounts: allowed_accounts__.unwrap_or_default(),
                    denied_accounts: denied_accounts__.unwrap_or_default(),
                    allow_overflow: allow_overflow__,
                    auto_switch: auto_switch__,
                    apply_immediately: apply_immediately__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.PutProfileRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PutTeamMemberRequest {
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
        if !self.principal.is_empty() {
            len += 1;
        }
        if !self.username.is_empty() {
            len += 1;
        }
        if self.can_hold_handle {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.PutTeamMemberRequest", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if !self.username.is_empty() {
            struct_ser.serialize_field("username", &self.username)?;
        }
        if self.can_hold_handle {
            struct_ser.serialize_field("can_hold_handle", &self.can_hold_handle)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PutTeamMemberRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "principal",
            "username",
            "can_hold_handle",
            "canHoldHandle",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Principal,
            Username,
            CanHoldHandle,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "principal" => Ok(GeneratedField::Principal),
                            "username" => Ok(GeneratedField::Username),
                            "canHoldHandle" | "can_hold_handle" => Ok(GeneratedField::CanHoldHandle),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PutTeamMemberRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.PutTeamMemberRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PutTeamMemberRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut principal__ = None;
                let mut username__ = None;
                let mut can_hold_handle__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Username => {
                            if username__.is_some() {
                                return Err(serde::de::Error::duplicate_field("username"));
                            }
                            username__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CanHoldHandle => {
                            if can_hold_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canHoldHandle"));
                            }
                            can_hold_handle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PutTeamMemberRequest {
                    kind: kind__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    username: username__.unwrap_or_default(),
                    can_hold_handle: can_hold_handle__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.PutTeamMemberRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PutVerifiedStateRequest {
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
        if !self.source.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.PutVerifiedStateRequest", len)?;
        if !self.image.is_empty() {
            struct_ser.serialize_field("image", &self.image)?;
        }
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PutVerifiedStateRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "image",
            "source",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Image,
            Source,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "source" => Ok(GeneratedField::Source),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PutVerifiedStateRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.PutVerifiedStateRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PutVerifiedStateRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut image__ = None;
                let mut source__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PutVerifiedStateRequest {
                    image: image__.unwrap_or_default(),
                    source: source__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.PutVerifiedStateRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for PutWakeSpecRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.node_url.is_empty() {
            len += 1;
        }
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.vm_name.is_empty() {
            len += 1;
        }
        if !self.state_drive.is_empty() {
            len += 1;
        }
        if !self.secrets_drive.is_empty() {
            len += 1;
        }
        if self.secrets_drive_read_only.is_some() {
            len += 1;
        }
        if !self.drives.is_empty() {
            len += 1;
        }
        if !self.shares.is_empty() {
            len += 1;
        }
        if !self.network_id.is_empty() {
            len += 1;
        }
        if self.cores != 0 {
            len += 1;
        }
        if self.memory_gib != 0 {
            len += 1;
        }
        if !self.root_size.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if !self.runs_as.is_empty() {
            len += 1;
        }
        if !self.env.is_empty() {
            len += 1;
        }
        if !self.restart_policy.is_empty() {
            len += 1;
        }
        if self.max_idle_minutes != 0 {
            len += 1;
        }
        if self.max_duration_minutes != 0 {
            len += 1;
        }
        if self.stopped_ttl_sec != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.PutWakeSpecRequest", len)?;
        if !self.node_url.is_empty() {
            struct_ser.serialize_field("node_url", &self.node_url)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.vm_name.is_empty() {
            struct_ser.serialize_field("vm_name", &self.vm_name)?;
        }
        if !self.state_drive.is_empty() {
            struct_ser.serialize_field("state_drive", &self.state_drive)?;
        }
        if !self.secrets_drive.is_empty() {
            struct_ser.serialize_field("secrets_drive", &self.secrets_drive)?;
        }
        if let Some(v) = self.secrets_drive_read_only.as_ref() {
            struct_ser.serialize_field("secrets_drive_read_only", v)?;
        }
        if !self.drives.is_empty() {
            struct_ser.serialize_field("drives", &self.drives)?;
        }
        if !self.shares.is_empty() {
            struct_ser.serialize_field("shares", &self.shares)?;
        }
        if !self.network_id.is_empty() {
            struct_ser.serialize_field("network_id", &self.network_id)?;
        }
        if self.cores != 0 {
            struct_ser.serialize_field("cores", &self.cores)?;
        }
        if self.memory_gib != 0 {
            struct_ser.serialize_field("memory_gib", &self.memory_gib)?;
        }
        if !self.root_size.is_empty() {
            struct_ser.serialize_field("root_size", &self.root_size)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if !self.runs_as.is_empty() {
            struct_ser.serialize_field("runs_as", &self.runs_as)?;
        }
        if !self.env.is_empty() {
            struct_ser.serialize_field("env", &self.env)?;
        }
        if !self.restart_policy.is_empty() {
            struct_ser.serialize_field("restart_policy", &self.restart_policy)?;
        }
        if self.max_idle_minutes != 0 {
            struct_ser.serialize_field("max_idle_minutes", &self.max_idle_minutes)?;
        }
        if self.max_duration_minutes != 0 {
            struct_ser.serialize_field("max_duration_minutes", &self.max_duration_minutes)?;
        }
        if self.stopped_ttl_sec != 0 {
            struct_ser.serialize_field("stopped_ttl_sec", &self.stopped_ttl_sec)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for PutWakeSpecRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "node_url",
            "nodeUrl",
            "node_id",
            "nodeId",
            "vm_name",
            "vmName",
            "state_drive",
            "stateDrive",
            "secrets_drive",
            "secretsDrive",
            "secrets_drive_read_only",
            "secretsDriveReadOnly",
            "drives",
            "shares",
            "network_id",
            "networkId",
            "cores",
            "memory_gib",
            "memoryGib",
            "root_size",
            "rootSize",
            "tags",
            "runs_as",
            "runsAs",
            "env",
            "restart_policy",
            "restartPolicy",
            "max_idle_minutes",
            "maxIdleMinutes",
            "max_duration_minutes",
            "maxDurationMinutes",
            "stopped_ttl_sec",
            "stoppedTtlSec",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            NodeUrl,
            NodeId,
            VmName,
            StateDrive,
            SecretsDrive,
            SecretsDriveReadOnly,
            Drives,
            Shares,
            NetworkId,
            Cores,
            MemoryGib,
            RootSize,
            Tags,
            RunsAs,
            Env,
            RestartPolicy,
            MaxIdleMinutes,
            MaxDurationMinutes,
            StoppedTtlSec,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "nodeUrl" | "node_url" => Ok(GeneratedField::NodeUrl),
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "vmName" | "vm_name" => Ok(GeneratedField::VmName),
                            "stateDrive" | "state_drive" => Ok(GeneratedField::StateDrive),
                            "secretsDrive" | "secrets_drive" => Ok(GeneratedField::SecretsDrive),
                            "secretsDriveReadOnly" | "secrets_drive_read_only" => Ok(GeneratedField::SecretsDriveReadOnly),
                            "drives" => Ok(GeneratedField::Drives),
                            "shares" => Ok(GeneratedField::Shares),
                            "networkId" | "network_id" => Ok(GeneratedField::NetworkId),
                            "cores" => Ok(GeneratedField::Cores),
                            "memoryGib" | "memory_gib" => Ok(GeneratedField::MemoryGib),
                            "rootSize" | "root_size" => Ok(GeneratedField::RootSize),
                            "tags" => Ok(GeneratedField::Tags),
                            "runsAs" | "runs_as" => Ok(GeneratedField::RunsAs),
                            "env" => Ok(GeneratedField::Env),
                            "restartPolicy" | "restart_policy" => Ok(GeneratedField::RestartPolicy),
                            "maxIdleMinutes" | "max_idle_minutes" => Ok(GeneratedField::MaxIdleMinutes),
                            "maxDurationMinutes" | "max_duration_minutes" => Ok(GeneratedField::MaxDurationMinutes),
                            "stoppedTtlSec" | "stopped_ttl_sec" => Ok(GeneratedField::StoppedTtlSec),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = PutWakeSpecRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.PutWakeSpecRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<PutWakeSpecRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut node_url__ = None;
                let mut node_id__ = None;
                let mut vm_name__ = None;
                let mut state_drive__ = None;
                let mut secrets_drive__ = None;
                let mut secrets_drive_read_only__ = None;
                let mut drives__ = None;
                let mut shares__ = None;
                let mut network_id__ = None;
                let mut cores__ = None;
                let mut memory_gib__ = None;
                let mut root_size__ = None;
                let mut tags__ = None;
                let mut runs_as__ = None;
                let mut env__ = None;
                let mut restart_policy__ = None;
                let mut max_idle_minutes__ = None;
                let mut max_duration_minutes__ = None;
                let mut stopped_ttl_sec__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::NodeUrl => {
                            if node_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeUrl"));
                            }
                            node_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeId => {
                            if node_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeId"));
                            }
                            node_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VmName => {
                            if vm_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmName"));
                            }
                            vm_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StateDrive => {
                            if state_drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stateDrive"));
                            }
                            state_drive__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretsDrive => {
                            if secrets_drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretsDrive"));
                            }
                            secrets_drive__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretsDriveReadOnly => {
                            if secrets_drive_read_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretsDriveReadOnly"));
                            }
                            secrets_drive_read_only__ = map_.next_value()?;
                        }
                        GeneratedField::Drives => {
                            if drives__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drives"));
                            }
                            drives__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Shares => {
                            if shares__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shares"));
                            }
                            shares__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NetworkId => {
                            if network_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("networkId"));
                            }
                            network_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Cores => {
                            if cores__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cores"));
                            }
                            cores__ = 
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
                        GeneratedField::RootSize => {
                            if root_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rootSize"));
                            }
                            root_size__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RunsAs => {
                            if runs_as__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runsAs"));
                            }
                            runs_as__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Env => {
                            if env__.is_some() {
                                return Err(serde::de::Error::duplicate_field("env"));
                            }
                            env__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::RestartPolicy => {
                            if restart_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartPolicy"));
                            }
                            restart_policy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MaxIdleMinutes => {
                            if max_idle_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxIdleMinutes"));
                            }
                            max_idle_minutes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxDurationMinutes => {
                            if max_duration_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxDurationMinutes"));
                            }
                            max_duration_minutes__ = 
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
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(PutWakeSpecRequest {
                    node_url: node_url__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    vm_name: vm_name__.unwrap_or_default(),
                    state_drive: state_drive__.unwrap_or_default(),
                    secrets_drive: secrets_drive__.unwrap_or_default(),
                    secrets_drive_read_only: secrets_drive_read_only__,
                    drives: drives__.unwrap_or_default(),
                    shares: shares__.unwrap_or_default(),
                    network_id: network_id__.unwrap_or_default(),
                    cores: cores__.unwrap_or_default(),
                    memory_gib: memory_gib__.unwrap_or_default(),
                    root_size: root_size__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    runs_as: runs_as__.unwrap_or_default(),
                    env: env__.unwrap_or_default(),
                    restart_policy: restart_policy__.unwrap_or_default(),
                    max_idle_minutes: max_idle_minutes__.unwrap_or_default(),
                    max_duration_minutes: max_duration_minutes__.unwrap_or_default(),
                    stopped_ttl_sec: stopped_ttl_sec__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.PutWakeSpecRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RecoverAgentResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.action.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if !self.lock_holder.is_empty() {
            len += 1;
        }
        if !self.unhealthy_reason.is_empty() {
            len += 1;
        }
        if !self.last_recovery_replacement_id.is_empty() {
            len += 1;
        }
        if self.revert_image {
            len += 1;
        }
        if self.revert_profile {
            len += 1;
        }
        if !self.target_image.is_empty() {
            len += 1;
        }
        if self.replacement.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.RecoverAgentResponse", len)?;
        if !self.action.is_empty() {
            struct_ser.serialize_field("action", &self.action)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if !self.lock_holder.is_empty() {
            struct_ser.serialize_field("lock_holder", &self.lock_holder)?;
        }
        if !self.unhealthy_reason.is_empty() {
            struct_ser.serialize_field("unhealthy_reason", &self.unhealthy_reason)?;
        }
        if !self.last_recovery_replacement_id.is_empty() {
            struct_ser.serialize_field("last_recovery_replacement_id", &self.last_recovery_replacement_id)?;
        }
        if self.revert_image {
            struct_ser.serialize_field("revert_image", &self.revert_image)?;
        }
        if self.revert_profile {
            struct_ser.serialize_field("revert_profile", &self.revert_profile)?;
        }
        if !self.target_image.is_empty() {
            struct_ser.serialize_field("target_image", &self.target_image)?;
        }
        if let Some(v) = self.replacement.as_ref() {
            struct_ser.serialize_field("replacement", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RecoverAgentResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "action",
            "reason",
            "lock_holder",
            "lockHolder",
            "unhealthy_reason",
            "unhealthyReason",
            "last_recovery_replacement_id",
            "lastRecoveryReplacementId",
            "revert_image",
            "revertImage",
            "revert_profile",
            "revertProfile",
            "target_image",
            "targetImage",
            "replacement",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Action,
            Reason,
            LockHolder,
            UnhealthyReason,
            LastRecoveryReplacementId,
            RevertImage,
            RevertProfile,
            TargetImage,
            Replacement,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "action" => Ok(GeneratedField::Action),
                            "reason" => Ok(GeneratedField::Reason),
                            "lockHolder" | "lock_holder" => Ok(GeneratedField::LockHolder),
                            "unhealthyReason" | "unhealthy_reason" => Ok(GeneratedField::UnhealthyReason),
                            "lastRecoveryReplacementId" | "last_recovery_replacement_id" => Ok(GeneratedField::LastRecoveryReplacementId),
                            "revertImage" | "revert_image" => Ok(GeneratedField::RevertImage),
                            "revertProfile" | "revert_profile" => Ok(GeneratedField::RevertProfile),
                            "targetImage" | "target_image" => Ok(GeneratedField::TargetImage),
                            "replacement" => Ok(GeneratedField::Replacement),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RecoverAgentResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.RecoverAgentResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RecoverAgentResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut action__ = None;
                let mut reason__ = None;
                let mut lock_holder__ = None;
                let mut unhealthy_reason__ = None;
                let mut last_recovery_replacement_id__ = None;
                let mut revert_image__ = None;
                let mut revert_profile__ = None;
                let mut target_image__ = None;
                let mut replacement__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LockHolder => {
                            if lock_holder__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lockHolder"));
                            }
                            lock_holder__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UnhealthyReason => {
                            if unhealthy_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("unhealthyReason"));
                            }
                            unhealthy_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LastRecoveryReplacementId => {
                            if last_recovery_replacement_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lastRecoveryReplacementId"));
                            }
                            last_recovery_replacement_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RevertImage => {
                            if revert_image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revertImage"));
                            }
                            revert_image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RevertProfile => {
                            if revert_profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("revertProfile"));
                            }
                            revert_profile__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TargetImage => {
                            if target_image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("targetImage"));
                            }
                            target_image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Replacement => {
                            if replacement__.is_some() {
                                return Err(serde::de::Error::duplicate_field("replacement"));
                            }
                            replacement__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RecoverAgentResponse {
                    action: action__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    lock_holder: lock_holder__.unwrap_or_default(),
                    unhealthy_reason: unhealthy_reason__.unwrap_or_default(),
                    last_recovery_replacement_id: last_recovery_replacement_id__.unwrap_or_default(),
                    revert_image: revert_image__.unwrap_or_default(),
                    revert_profile: revert_profile__.unwrap_or_default(),
                    target_image: target_image__.unwrap_or_default(),
                    replacement: replacement__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.RecoverAgentResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReleaseAgentRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.workflow_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ReleaseAgentRequest", len)?;
        if !self.workflow_id.is_empty() {
            struct_ser.serialize_field("workflow_id", &self.workflow_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReleaseAgentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "workflow_id",
            "workflowId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            WorkflowId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "workflowId" | "workflow_id" => Ok(GeneratedField::WorkflowId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReleaseAgentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ReleaseAgentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReleaseAgentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut workflow_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::WorkflowId => {
                            if workflow_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("workflowId"));
                            }
                            workflow_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReleaseAgentRequest {
                    workflow_id: workflow_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ReleaseAgentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RenewAgentLeaseRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.workflow_id.is_empty() {
            len += 1;
        }
        if self.lease_ttl_seconds != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.RenewAgentLeaseRequest", len)?;
        if !self.workflow_id.is_empty() {
            struct_ser.serialize_field("workflow_id", &self.workflow_id)?;
        }
        if self.lease_ttl_seconds != 0 {
            struct_ser.serialize_field("lease_ttl_seconds", &self.lease_ttl_seconds)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RenewAgentLeaseRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "workflow_id",
            "workflowId",
            "lease_ttl_seconds",
            "leaseTtlSeconds",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            WorkflowId,
            LeaseTtlSeconds,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "workflowId" | "workflow_id" => Ok(GeneratedField::WorkflowId),
                            "leaseTtlSeconds" | "lease_ttl_seconds" => Ok(GeneratedField::LeaseTtlSeconds),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RenewAgentLeaseRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.RenewAgentLeaseRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RenewAgentLeaseRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut workflow_id__ = None;
                let mut lease_ttl_seconds__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::WorkflowId => {
                            if workflow_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("workflowId"));
                            }
                            workflow_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeaseTtlSeconds => {
                            if lease_ttl_seconds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leaseTtlSeconds"));
                            }
                            lease_ttl_seconds__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RenewAgentLeaseRequest {
                    workflow_id: workflow_id__.unwrap_or_default(),
                    lease_ttl_seconds: lease_ttl_seconds__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.RenewAgentLeaseRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReplacementLock {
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
        if !self.holder.is_empty() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ReplacementLock", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.holder.is_empty() {
            struct_ser.serialize_field("holder", &self.holder)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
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
impl<'de> serde::Deserialize<'de> for ReplacementLock {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "holder",
            "reason",
            "expires_at",
            "expiresAt",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            Holder,
            Reason,
            ExpiresAt,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "holder" => Ok(GeneratedField::Holder),
                            "reason" => Ok(GeneratedField::Reason),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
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
            type Value = ReplacementLock;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ReplacementLock")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReplacementLock, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut holder__ = None;
                let mut reason__ = None;
                let mut expires_at__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Holder => {
                            if holder__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holder"));
                            }
                            holder__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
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
                Ok(ReplacementLock {
                    agent_id: agent_id__.unwrap_or_default(),
                    holder: holder__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    expires_at: expires_at__,
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ReplacementLock", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReplacementLockConflict {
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
        if !self.title.is_empty() {
            len += 1;
        }
        if self.status != 0 {
            len += 1;
        }
        if !self.detail.is_empty() {
            len += 1;
        }
        if !self.instance.is_empty() {
            len += 1;
        }
        if !self.holder.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ReplacementLockConflict", len)?;
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if self.status != 0 {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.detail.is_empty() {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        if !self.instance.is_empty() {
            struct_ser.serialize_field("instance", &self.instance)?;
        }
        if !self.holder.is_empty() {
            struct_ser.serialize_field("holder", &self.holder)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReplacementLockConflict {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "type",
            "title",
            "status",
            "detail",
            "instance",
            "holder",
            "expires_at",
            "expiresAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
            Title,
            Status,
            Detail,
            Instance,
            Holder,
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
                            "type" => Ok(GeneratedField::Type),
                            "title" => Ok(GeneratedField::Title),
                            "status" => Ok(GeneratedField::Status),
                            "detail" => Ok(GeneratedField::Detail),
                            "instance" => Ok(GeneratedField::Instance),
                            "holder" => Ok(GeneratedField::Holder),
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
            type Value = ReplacementLockConflict;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ReplacementLockConflict")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReplacementLockConflict, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                let mut title__ = None;
                let mut status__ = None;
                let mut detail__ = None;
                let mut instance__ = None;
                let mut holder__ = None;
                let mut expires_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Instance => {
                            if instance__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instance"));
                            }
                            instance__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Holder => {
                            if holder__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holder"));
                            }
                            holder__ = Some(map_.next_value()?);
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
                Ok(ReplacementLockConflict {
                    r#type: r#type__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                    instance: instance__.unwrap_or_default(),
                    holder: holder__.unwrap_or_default(),
                    expires_at: expires_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ReplacementLockConflict", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for ReportAppliedProfileRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.applied_profile_revision.is_some() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.harness.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ReportAppliedProfileRequest", len)?;
        if let Some(v) = self.applied_profile_revision.as_ref() {
            struct_ser.serialize_field("applied_profile_revision", v)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.harness.is_empty() {
            struct_ser.serialize_field("harness", &self.harness)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReportAppliedProfileRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "applied_profile_revision",
            "appliedProfileRevision",
            "runtime",
            "harness",
            "model",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AppliedProfileRevision,
            Runtime,
            Harness,
            Model,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "appliedProfileRevision" | "applied_profile_revision" => Ok(GeneratedField::AppliedProfileRevision),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "harness" => Ok(GeneratedField::Harness),
                            "model" => Ok(GeneratedField::Model),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReportAppliedProfileRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ReportAppliedProfileRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReportAppliedProfileRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut applied_profile_revision__ = None;
                let mut runtime__ = None;
                let mut harness__ = None;
                let mut model__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AppliedProfileRevision => {
                            if applied_profile_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("appliedProfileRevision"));
                            }
                            applied_profile_revision__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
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
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReportAppliedProfileRequest {
                    applied_profile_revision: applied_profile_revision__,
                    runtime: runtime__.unwrap_or_default(),
                    harness: harness__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ReportAppliedProfileRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ReportSignInStateRequest {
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
        if self.connected.is_some() {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if !self.request_id.is_empty() {
            len += 1;
        }
        if !self.start_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ReportSignInStateRequest", len)?;
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if let Some(v) = self.connected.as_ref() {
            struct_ser.serialize_field("connected", v)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if !self.request_id.is_empty() {
            struct_ser.serialize_field("request_id", &self.request_id)?;
        }
        if !self.start_id.is_empty() {
            struct_ser.serialize_field("start_id", &self.start_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ReportSignInStateRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "state",
            "connected",
            "reason",
            "request_id",
            "requestId",
            "start_id",
            "startId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            State,
            Connected,
            Reason,
            RequestId,
            StartId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "connected" => Ok(GeneratedField::Connected),
                            "reason" => Ok(GeneratedField::Reason),
                            "requestId" | "request_id" => Ok(GeneratedField::RequestId),
                            "startId" | "start_id" => Ok(GeneratedField::StartId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ReportSignInStateRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ReportSignInStateRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ReportSignInStateRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut state__ = None;
                let mut connected__ = None;
                let mut reason__ = None;
                let mut request_id__ = None;
                let mut start_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Connected => {
                            if connected__.is_some() {
                                return Err(serde::de::Error::duplicate_field("connected"));
                            }
                            connected__ = map_.next_value()?;
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RequestId => {
                            if request_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("requestId"));
                            }
                            request_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartId => {
                            if start_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startId"));
                            }
                            start_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ReportSignInStateRequest {
                    state: state__.unwrap_or_default(),
                    connected: connected__,
                    reason: reason__.unwrap_or_default(),
                    request_id: request_id__.unwrap_or_default(),
                    start_id: start_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ReportSignInStateRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ResolveCandidatesRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.agent.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ResolveCandidatesRequest", len)?;
        if !self.agent.is_empty() {
            struct_ser.serialize_field("agent", &self.agent)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ResolveCandidatesRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent",
            "model",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Agent,
            Model,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "agent" => Ok(GeneratedField::Agent),
                            "model" => Ok(GeneratedField::Model),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ResolveCandidatesRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ResolveCandidatesRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ResolveCandidatesRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent__ = None;
                let mut model__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Agent => {
                            if agent__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agent"));
                            }
                            agent__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ResolveCandidatesRequest {
                    agent: agent__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ResolveCandidatesRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ResolveCandidatesResponse {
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
        if !self.canonical_model.is_empty() {
            len += 1;
        }
        if !self.strategy.is_empty() {
            len += 1;
        }
        if self.avoid_cold_start.is_some() {
            len += 1;
        }
        if !self.candidates.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ResolveCandidatesResponse", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.canonical_model.is_empty() {
            struct_ser.serialize_field("canonical_model", &self.canonical_model)?;
        }
        if !self.strategy.is_empty() {
            struct_ser.serialize_field("strategy", &self.strategy)?;
        }
        if let Some(v) = self.avoid_cold_start.as_ref() {
            struct_ser.serialize_field("avoid_cold_start", v)?;
        }
        if !self.candidates.is_empty() {
            struct_ser.serialize_field("candidates", &self.candidates)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ResolveCandidatesResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "canonical_model",
            "canonicalModel",
            "strategy",
            "avoid_cold_start",
            "avoidColdStart",
            "candidates",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            CanonicalModel,
            Strategy,
            AvoidColdStart,
            Candidates,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "canonicalModel" | "canonical_model" => Ok(GeneratedField::CanonicalModel),
                            "strategy" => Ok(GeneratedField::Strategy),
                            "avoidColdStart" | "avoid_cold_start" => Ok(GeneratedField::AvoidColdStart),
                            "candidates" => Ok(GeneratedField::Candidates),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ResolveCandidatesResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ResolveCandidatesResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ResolveCandidatesResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut canonical_model__ = None;
                let mut strategy__ = None;
                let mut avoid_cold_start__ = None;
                let mut candidates__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CanonicalModel => {
                            if canonical_model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canonicalModel"));
                            }
                            canonical_model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Strategy => {
                            if strategy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("strategy"));
                            }
                            strategy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AvoidColdStart => {
                            if avoid_cold_start__.is_some() {
                                return Err(serde::de::Error::duplicate_field("avoidColdStart"));
                            }
                            avoid_cold_start__ = map_.next_value()?;
                        }
                        GeneratedField::Candidates => {
                            if candidates__.is_some() {
                                return Err(serde::de::Error::duplicate_field("candidates"));
                            }
                            candidates__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ResolveCandidatesResponse {
                    agent_id: agent_id__.unwrap_or_default(),
                    canonical_model: canonical_model__.unwrap_or_default(),
                    strategy: strategy__.unwrap_or_default(),
                    avoid_cold_start: avoid_cold_start__,
                    candidates: candidates__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ResolveCandidatesResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ResolveRuntimeImageRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.tool_set.is_empty() {
            len += 1;
        }
        if !self.current_image.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ResolveRuntimeImageRequest", len)?;
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.tool_set.is_empty() {
            struct_ser.serialize_field("tool_set", &self.tool_set)?;
        }
        if !self.current_image.is_empty() {
            struct_ser.serialize_field("current_image", &self.current_image)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ResolveRuntimeImageRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "runtime",
            "tool_set",
            "toolSet",
            "current_image",
            "currentImage",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Runtime,
            ToolSet,
            CurrentImage,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "runtime" => Ok(GeneratedField::Runtime),
                            "toolSet" | "tool_set" => Ok(GeneratedField::ToolSet),
                            "currentImage" | "current_image" => Ok(GeneratedField::CurrentImage),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ResolveRuntimeImageRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ResolveRuntimeImageRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ResolveRuntimeImageRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut runtime__ = None;
                let mut tool_set__ = None;
                let mut current_image__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToolSet => {
                            if tool_set__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolSet"));
                            }
                            tool_set__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentImage => {
                            if current_image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentImage"));
                            }
                            current_image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ResolveRuntimeImageRequest {
                    runtime: runtime__.unwrap_or_default(),
                    tool_set: tool_set__.unwrap_or_default(),
                    current_image: current_image__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ResolveRuntimeImageRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RoleRecord {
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
        if !self.parent_id.is_empty() {
            len += 1;
        }
        if self.builtin {
            len += 1;
        }
        if self.builtin_version != 0 {
            len += 1;
        }
        if !self.owner_team_id.is_empty() {
            len += 1;
        }
        if !self.lock.is_empty() {
            len += 1;
        }
        if self.locked {
            len += 1;
        }
        if !self.locked_reason.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.RoleRecord", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.parent_id.is_empty() {
            struct_ser.serialize_field("parent_id", &self.parent_id)?;
        }
        if self.builtin {
            struct_ser.serialize_field("builtin", &self.builtin)?;
        }
        if self.builtin_version != 0 {
            struct_ser.serialize_field("builtin_version", &self.builtin_version)?;
        }
        if !self.owner_team_id.is_empty() {
            struct_ser.serialize_field("owner_team_id", &self.owner_team_id)?;
        }
        if !self.lock.is_empty() {
            struct_ser.serialize_field("lock", &self.lock)?;
        }
        if self.locked {
            struct_ser.serialize_field("locked", &self.locked)?;
        }
        if !self.locked_reason.is_empty() {
            struct_ser.serialize_field("locked_reason", &self.locked_reason)?;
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
impl<'de> serde::Deserialize<'de> for RoleRecord {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "ID",
            "name",
            "Name",
            "parent_id",
            "ParentID",
            "builtin",
            "builtin_version",
            "builtinVersion",
            "owner_team_id",
            "ownerTeamId",
            "lock",
            "locked",
            "locked_reason",
            "lockedReason",
            "created_at",
            "CreatedAt",
            "updated_at",
            "UpdatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            ParentId,
            Builtin,
            BuiltinVersion,
            OwnerTeamId,
            Lock,
            Locked,
            LockedReason,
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
                            "ID" | "id" => Ok(GeneratedField::Id),
                            "Name" | "name" => Ok(GeneratedField::Name),
                            "ParentID" | "parent_id" => Ok(GeneratedField::ParentId),
                            "builtin" => Ok(GeneratedField::Builtin),
                            "builtinVersion" | "builtin_version" => Ok(GeneratedField::BuiltinVersion),
                            "ownerTeamId" | "owner_team_id" => Ok(GeneratedField::OwnerTeamId),
                            "lock" => Ok(GeneratedField::Lock),
                            "locked" => Ok(GeneratedField::Locked),
                            "lockedReason" | "locked_reason" => Ok(GeneratedField::LockedReason),
                            "CreatedAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "UpdatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RoleRecord;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.RoleRecord")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RoleRecord, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut parent_id__ = None;
                let mut builtin__ = None;
                let mut builtin_version__ = None;
                let mut owner_team_id__ = None;
                let mut lock__ = None;
                let mut locked__ = None;
                let mut locked_reason__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ID"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ParentId => {
                            if parent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ParentID"));
                            }
                            parent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Builtin => {
                            if builtin__.is_some() {
                                return Err(serde::de::Error::duplicate_field("builtin"));
                            }
                            builtin__ = Some(map_.next_value()?);
                        }
                        GeneratedField::BuiltinVersion => {
                            if builtin_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("builtinVersion"));
                            }
                            builtin_version__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::OwnerTeamId => {
                            if owner_team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ownerTeamId"));
                            }
                            owner_team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Lock => {
                            if lock__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lock"));
                            }
                            lock__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Locked => {
                            if locked__.is_some() {
                                return Err(serde::de::Error::duplicate_field("locked"));
                            }
                            locked__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LockedReason => {
                            if locked_reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("lockedReason"));
                            }
                            locked_reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("CreatedAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("UpdatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RoleRecord {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    parent_id: parent_id__.unwrap_or_default(),
                    builtin: builtin__.unwrap_or_default(),
                    builtin_version: builtin_version__.unwrap_or_default(),
                    owner_team_id: owner_team_id__.unwrap_or_default(),
                    lock: lock__.unwrap_or_default(),
                    locked: locked__.unwrap_or_default(),
                    locked_reason: locked_reason__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.RoleRecord", FIELDS, GeneratedVisitor)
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
        if !self.hold_check.is_empty() {
            len += 1;
        }
        if !self.hold_id.is_empty() {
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
        if !self.hold_check.is_empty() {
            struct_ser.serialize_field("hold_check", &self.hold_check)?;
        }
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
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
            "hold_check",
            "holdCheck",
            "hold_id",
            "holdId",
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
            HoldCheck,
            HoldId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "holdCheck" | "hold_check" => Ok(GeneratedField::HoldCheck),
                            "holdId" | "hold_id" => Ok(GeneratedField::HoldId),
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
                let mut hold_check__ = None;
                let mut hold_id__ = None;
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
                        GeneratedField::HoldCheck => {
                            if hold_check__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdCheck"));
                            }
                            hold_check__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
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
                    hold_check: hold_check__.unwrap_or_default(),
                    hold_id: hold_id__.unwrap_or_default(),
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
impl serde::Serialize for RoutingCandidate {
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
        if !self.tier.is_empty() {
            len += 1;
        }
        if !self.credential_source.is_empty() {
            len += 1;
        }
        if self.allot.is_some() {
            len += 1;
        }
        if self.profile.is_some() {
            len += 1;
        }
        if !self.credential_share.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.RoutingCandidate", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.tier.is_empty() {
            struct_ser.serialize_field("tier", &self.tier)?;
        }
        if !self.credential_source.is_empty() {
            struct_ser.serialize_field("credential_source", &self.credential_source)?;
        }
        if let Some(v) = self.allot.as_ref() {
            struct_ser.serialize_field("allot", v)?;
        }
        if let Some(v) = self.profile.as_ref() {
            struct_ser.serialize_field("profile", v)?;
        }
        if !self.credential_share.is_empty() {
            struct_ser.serialize_field("credential_share", &self.credential_share)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RoutingCandidate {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "tier",
            "credential_source",
            "credentialSource",
            "allot",
            "profile",
            "credential_share",
            "credentialShare",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Tier,
            CredentialSource,
            Allot,
            Profile,
            CredentialShare,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "tier" => Ok(GeneratedField::Tier),
                            "credentialSource" | "credential_source" => Ok(GeneratedField::CredentialSource),
                            "allot" => Ok(GeneratedField::Allot),
                            "profile" => Ok(GeneratedField::Profile),
                            "credentialShare" | "credential_share" => Ok(GeneratedField::CredentialShare),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RoutingCandidate;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.RoutingCandidate")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RoutingCandidate, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut tier__ = None;
                let mut credential_source__ = None;
                let mut allot__ = None;
                let mut profile__ = None;
                let mut credential_share__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tier => {
                            if tier__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tier"));
                            }
                            tier__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CredentialSource => {
                            if credential_source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialSource"));
                            }
                            credential_source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Allot => {
                            if allot__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allot"));
                            }
                            allot__ = map_.next_value()?;
                        }
                        GeneratedField::Profile => {
                            if profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profile"));
                            }
                            profile__ = map_.next_value()?;
                        }
                        GeneratedField::CredentialShare => {
                            if credential_share__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialShare"));
                            }
                            credential_share__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RoutingCandidate {
                    id: id__.unwrap_or_default(),
                    tier: tier__.unwrap_or_default(),
                    credential_source: credential_source__.unwrap_or_default(),
                    allot: allot__,
                    profile: profile__,
                    credential_share: credential_share__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.RoutingCandidate", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RuntimeImage {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.tool_set.is_empty() {
            len += 1;
        }
        if !self.image.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.RuntimeImage", len)?;
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.tool_set.is_empty() {
            struct_ser.serialize_field("tool_set", &self.tool_set)?;
        }
        if !self.image.is_empty() {
            struct_ser.serialize_field("image", &self.image)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RuntimeImage {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "runtime",
            "tool_set",
            "toolSet",
            "image",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Runtime,
            ToolSet,
            Image,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "runtime" => Ok(GeneratedField::Runtime),
                            "toolSet" | "tool_set" => Ok(GeneratedField::ToolSet),
                            "image" => Ok(GeneratedField::Image),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RuntimeImage;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.RuntimeImage")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RuntimeImage, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut runtime__ = None;
                let mut tool_set__ = None;
                let mut image__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToolSet => {
                            if tool_set__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolSet"));
                            }
                            tool_set__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Image => {
                            if image__.is_some() {
                                return Err(serde::de::Error::duplicate_field("image"));
                            }
                            image__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RuntimeImage {
                    runtime: runtime__.unwrap_or_default(),
                    tool_set: tool_set__.unwrap_or_default(),
                    image: image__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.RuntimeImage", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RuntimeImageNotFound {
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
        if self.status != 0 {
            len += 1;
        }
        if !self.detail.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if !self.tool_set.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.RuntimeImageNotFound", len)?;
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if self.status != 0 {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.detail.is_empty() {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if !self.tool_set.is_empty() {
            struct_ser.serialize_field("tool_set", &self.tool_set)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RuntimeImageNotFound {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "title",
            "status",
            "detail",
            "runtime",
            "tool_set",
            "toolSet",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Title,
            Status,
            Detail,
            Runtime,
            ToolSet,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "status" => Ok(GeneratedField::Status),
                            "detail" => Ok(GeneratedField::Detail),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "toolSet" | "tool_set" => Ok(GeneratedField::ToolSet),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RuntimeImageNotFound;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.RuntimeImageNotFound")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RuntimeImageNotFound, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut title__ = None;
                let mut status__ = None;
                let mut detail__ = None;
                let mut runtime__ = None;
                let mut tool_set__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToolSet => {
                            if tool_set__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolSet"));
                            }
                            tool_set__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RuntimeImageNotFound {
                    title: title__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    tool_set: tool_set__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.RuntimeImageNotFound", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SealedSignIn {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.request_id.is_empty() {
            len += 1;
        }
        if !self.sealed.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.SealedSignIn", len)?;
        if !self.request_id.is_empty() {
            struct_ser.serialize_field("request_id", &self.request_id)?;
        }
        if !self.sealed.is_empty() {
            struct_ser.serialize_field("sealed", &self.sealed)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SealedSignIn {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "request_id",
            "requestId",
            "sealed",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            RequestId,
            Sealed,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "requestId" | "request_id" => Ok(GeneratedField::RequestId),
                            "sealed" => Ok(GeneratedField::Sealed),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SealedSignIn;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.SealedSignIn")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SealedSignIn, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut request_id__ = None;
                let mut sealed__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::RequestId => {
                            if request_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("requestId"));
                            }
                            request_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Sealed => {
                            if sealed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sealed"));
                            }
                            sealed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SealedSignIn {
                    request_id: request_id__.unwrap_or_default(),
                    sealed: sealed__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.SealedSignIn", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetAgentPermissionsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.permissions.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.SetAgentPermissionsRequest", len)?;
        if !self.permissions.is_empty() {
            struct_ser.serialize_field("permissions", &self.permissions)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetAgentPermissionsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "permissions",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Permissions,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "permissions" => Ok(GeneratedField::Permissions),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetAgentPermissionsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.SetAgentPermissionsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetAgentPermissionsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut permissions__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Permissions => {
                            if permissions__.is_some() {
                                return Err(serde::de::Error::duplicate_field("permissions"));
                            }
                            permissions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetAgentPermissionsRequest {
                    permissions: permissions__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.SetAgentPermissionsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SetAgentRolesRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.roles.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.SetAgentRolesRequest", len)?;
        if !self.roles.is_empty() {
            struct_ser.serialize_field("roles", &self.roles)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SetAgentRolesRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "roles",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Roles,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "roles" => Ok(GeneratedField::Roles),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SetAgentRolesRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.SetAgentRolesRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SetAgentRolesRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut roles__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Roles => {
                            if roles__.is_some() {
                                return Err(serde::de::Error::duplicate_field("roles"));
                            }
                            roles__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SetAgentRolesRequest {
                    roles: roles__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.SetAgentRolesRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SignInRequest {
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
        if !self.request_id.is_empty() {
            len += 1;
        }
        if !self.account_id.is_empty() {
            len += 1;
        }
        if !self.public_key.is_empty() {
            len += 1;
        }
        if !self.host_id.is_empty() {
            len += 1;
        }
        if self.expires_at.is_some() {
            len += 1;
        }
        if !self.client_id.is_empty() {
            len += 1;
        }
        if !self.subject.is_empty() {
            len += 1;
        }
        if !self.start_id.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.user_code.is_empty() {
            len += 1;
        }
        if self.needs_input.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.SignInRequest", len)?;
        if self.version != 0 {
            struct_ser.serialize_field("version", &self.version)?;
        }
        if !self.request_id.is_empty() {
            struct_ser.serialize_field("request_id", &self.request_id)?;
        }
        if !self.account_id.is_empty() {
            struct_ser.serialize_field("account_id", &self.account_id)?;
        }
        if !self.public_key.is_empty() {
            struct_ser.serialize_field("public_key", &self.public_key)?;
        }
        if !self.host_id.is_empty() {
            struct_ser.serialize_field("host_id", &self.host_id)?;
        }
        if let Some(v) = self.expires_at.as_ref() {
            struct_ser.serialize_field("expires_at", v)?;
        }
        if !self.client_id.is_empty() {
            struct_ser.serialize_field("client_id", &self.client_id)?;
        }
        if !self.subject.is_empty() {
            struct_ser.serialize_field("subject", &self.subject)?;
        }
        if !self.start_id.is_empty() {
            struct_ser.serialize_field("start_id", &self.start_id)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.user_code.is_empty() {
            struct_ser.serialize_field("user_code", &self.user_code)?;
        }
        if let Some(v) = self.needs_input.as_ref() {
            struct_ser.serialize_field("needs_input", v)?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SignInRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "version",
            "request_id",
            "requestId",
            "account_id",
            "accountId",
            "public_key",
            "publicKey",
            "host_id",
            "hostId",
            "expires_at",
            "expiresAt",
            "client_id",
            "clientId",
            "subject",
            "start_id",
            "startId",
            "url",
            "user_code",
            "userCode",
            "needs_input",
            "needsInput",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Version,
            RequestId,
            AccountId,
            PublicKey,
            HostId,
            ExpiresAt,
            ClientId,
            Subject,
            StartId,
            Url,
            UserCode,
            NeedsInput,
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
                            "version" => Ok(GeneratedField::Version),
                            "requestId" | "request_id" => Ok(GeneratedField::RequestId),
                            "accountId" | "account_id" => Ok(GeneratedField::AccountId),
                            "publicKey" | "public_key" => Ok(GeneratedField::PublicKey),
                            "hostId" | "host_id" => Ok(GeneratedField::HostId),
                            "expiresAt" | "expires_at" => Ok(GeneratedField::ExpiresAt),
                            "clientId" | "client_id" => Ok(GeneratedField::ClientId),
                            "subject" => Ok(GeneratedField::Subject),
                            "startId" | "start_id" => Ok(GeneratedField::StartId),
                            "url" => Ok(GeneratedField::Url),
                            "userCode" | "user_code" => Ok(GeneratedField::UserCode),
                            "needsInput" | "needs_input" => Ok(GeneratedField::NeedsInput),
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
            type Value = SignInRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.SignInRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SignInRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut version__ = None;
                let mut request_id__ = None;
                let mut account_id__ = None;
                let mut public_key__ = None;
                let mut host_id__ = None;
                let mut expires_at__ = None;
                let mut client_id__ = None;
                let mut subject__ = None;
                let mut start_id__ = None;
                let mut url__ = None;
                let mut user_code__ = None;
                let mut needs_input__ = None;
                let mut created_at__ = None;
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
                        GeneratedField::RequestId => {
                            if request_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("requestId"));
                            }
                            request_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AccountId => {
                            if account_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("accountId"));
                            }
                            account_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PublicKey => {
                            if public_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("publicKey"));
                            }
                            public_key__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HostId => {
                            if host_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("hostId"));
                            }
                            host_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpiresAt => {
                            if expires_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expiresAt"));
                            }
                            expires_at__ = map_.next_value()?;
                        }
                        GeneratedField::ClientId => {
                            if client_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("clientId"));
                            }
                            client_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Subject => {
                            if subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subject"));
                            }
                            subject__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StartId => {
                            if start_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startId"));
                            }
                            start_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UserCode => {
                            if user_code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("userCode"));
                            }
                            user_code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NeedsInput => {
                            if needs_input__.is_some() {
                                return Err(serde::de::Error::duplicate_field("needsInput"));
                            }
                            needs_input__ = map_.next_value()?;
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
                Ok(SignInRequest {
                    version: version__.unwrap_or_default(),
                    request_id: request_id__.unwrap_or_default(),
                    account_id: account_id__.unwrap_or_default(),
                    public_key: public_key__.unwrap_or_default(),
                    host_id: host_id__.unwrap_or_default(),
                    expires_at: expires_at__,
                    client_id: client_id__.unwrap_or_default(),
                    subject: subject__.unwrap_or_default(),
                    start_id: start_id__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    user_code: user_code__.unwrap_or_default(),
                    needs_input: needs_input__,
                    created_at: created_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.SignInRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SignInStatus {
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
        if self.connected {
            len += 1;
        }
        if !self.reason.is_empty() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        if self.start_requested_at.is_some() {
            len += 1;
        }
        if self.request.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.SignInStatus", len)?;
        if !self.state.is_empty() {
            struct_ser.serialize_field("state", &self.state)?;
        }
        if self.connected {
            struct_ser.serialize_field("connected", &self.connected)?;
        }
        if !self.reason.is_empty() {
            struct_ser.serialize_field("reason", &self.reason)?;
        }
        if let Some(v) = self.updated_at.as_ref() {
            struct_ser.serialize_field("updated_at", v)?;
        }
        if let Some(v) = self.start_requested_at.as_ref() {
            struct_ser.serialize_field("start_requested_at", v)?;
        }
        if let Some(v) = self.request.as_ref() {
            struct_ser.serialize_field("request", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SignInStatus {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "state",
            "connected",
            "reason",
            "updated_at",
            "updatedAt",
            "start_requested_at",
            "startRequestedAt",
            "request",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            State,
            Connected,
            Reason,
            UpdatedAt,
            StartRequestedAt,
            Request,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "connected" => Ok(GeneratedField::Connected),
                            "reason" => Ok(GeneratedField::Reason),
                            "updatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            "startRequestedAt" | "start_requested_at" => Ok(GeneratedField::StartRequestedAt),
                            "request" => Ok(GeneratedField::Request),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SignInStatus;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.SignInStatus")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SignInStatus, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut state__ = None;
                let mut connected__ = None;
                let mut reason__ = None;
                let mut updated_at__ = None;
                let mut start_requested_at__ = None;
                let mut request__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::State => {
                            if state__.is_some() {
                                return Err(serde::de::Error::duplicate_field("state"));
                            }
                            state__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Connected => {
                            if connected__.is_some() {
                                return Err(serde::de::Error::duplicate_field("connected"));
                            }
                            connected__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::StartRequestedAt => {
                            if start_requested_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("startRequestedAt"));
                            }
                            start_requested_at__ = map_.next_value()?;
                        }
                        GeneratedField::Request => {
                            if request__.is_some() {
                                return Err(serde::de::Error::duplicate_field("request"));
                            }
                            request__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SignInStatus {
                    state: state__.unwrap_or_default(),
                    connected: connected__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    updated_at: updated_at__,
                    start_requested_at: start_requested_at__,
                    request: request__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.SignInStatus", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StartAutoSwitchRequest {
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
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.agents.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.StartAutoSwitchRequest", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.agents.is_empty() {
            struct_ser.serialize_field("agents", &self.agents)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StartAutoSwitchRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "model",
            "agents",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            Model,
            Agents,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "model" => Ok(GeneratedField::Model),
                            "agents" => Ok(GeneratedField::Agents),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StartAutoSwitchRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.StartAutoSwitchRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StartAutoSwitchRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut model__ = None;
                let mut agents__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                        GeneratedField::Agents => {
                            if agents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agents"));
                            }
                            agents__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(StartAutoSwitchRequest {
                    account: account__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    agents: agents__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.StartAutoSwitchRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StartAutoSwitchResponse {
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
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.StartAutoSwitchResponse", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StartAutoSwitchResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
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
            type Value = StartAutoSwitchResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.StartAutoSwitchResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StartAutoSwitchResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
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
                Ok(StartAutoSwitchResponse {
                    id: id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.StartAutoSwitchResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SwitchAgentRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.enabled.is_some() {
            len += 1;
        }
        if self.now {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.SwitchAgentRequest", len)?;
        if let Some(v) = self.enabled.as_ref() {
            struct_ser.serialize_field("enabled", v)?;
        }
        if self.now {
            struct_ser.serialize_field("now", &self.now)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SwitchAgentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "enabled",
            "now",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Enabled,
            Now,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "now" => Ok(GeneratedField::Now),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SwitchAgentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.SwitchAgentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SwitchAgentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut enabled__ = None;
                let mut now__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Enabled => {
                            if enabled__.is_some() {
                                return Err(serde::de::Error::duplicate_field("enabled"));
                            }
                            enabled__ = map_.next_value()?;
                        }
                        GeneratedField::Now => {
                            if now__.is_some() {
                                return Err(serde::de::Error::duplicate_field("now"));
                            }
                            now__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SwitchAgentRequest {
                    enabled: enabled__,
                    now: now__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.SwitchAgentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TaskRecord {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.flow_task_ref.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.TaskRecord", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.flow_task_ref.is_empty() {
            struct_ser.serialize_field("flow_task_ref", &self.flow_task_ref)?;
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
impl<'de> serde::Deserialize<'de> for TaskRecord {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "ID",
            "team_id",
            "TeamID",
            "agent_id",
            "AgentID",
            "title",
            "Title",
            "description",
            "Description",
            "status",
            "Status",
            "flow_task_ref",
            "FlowTaskRef",
            "created_at",
            "CreatedAt",
            "updated_at",
            "UpdatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            TeamId,
            AgentId,
            Title,
            Description,
            Status,
            FlowTaskRef,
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
                            "ID" | "id" => Ok(GeneratedField::Id),
                            "TeamID" | "team_id" => Ok(GeneratedField::TeamId),
                            "AgentID" | "agent_id" => Ok(GeneratedField::AgentId),
                            "Title" | "title" => Ok(GeneratedField::Title),
                            "Description" | "description" => Ok(GeneratedField::Description),
                            "Status" | "status" => Ok(GeneratedField::Status),
                            "FlowTaskRef" | "flow_task_ref" => Ok(GeneratedField::FlowTaskRef),
                            "CreatedAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "UpdatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TaskRecord;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.TaskRecord")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TaskRecord, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut team_id__ = None;
                let mut agent_id__ = None;
                let mut title__ = None;
                let mut description__ = None;
                let mut status__ = None;
                let mut flow_task_ref__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ID"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("TeamID"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("AgentID"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FlowTaskRef => {
                            if flow_task_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("FlowTaskRef"));
                            }
                            flow_task_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("CreatedAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("UpdatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TaskRecord {
                    id: id__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    flow_task_ref: flow_task_ref__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.TaskRecord", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TeamDirectory {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.etag.is_empty() {
            len += 1;
        }
        if !self.teams.is_empty() {
            len += 1;
        }
        if self.team_count.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.TeamDirectory", len)?;
        if !self.etag.is_empty() {
            struct_ser.serialize_field("etag", &self.etag)?;
        }
        if !self.teams.is_empty() {
            struct_ser.serialize_field("teams", &self.teams)?;
        }
        if let Some(v) = self.team_count.as_ref() {
            struct_ser.serialize_field("team_count", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TeamDirectory {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "etag",
            "teams",
            "team_count",
            "teamCount",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Etag,
            Teams,
            TeamCount,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "etag" => Ok(GeneratedField::Etag),
                            "teams" => Ok(GeneratedField::Teams),
                            "teamCount" | "team_count" => Ok(GeneratedField::TeamCount),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TeamDirectory;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.TeamDirectory")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TeamDirectory, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut etag__ = None;
                let mut teams__ = None;
                let mut team_count__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Etag => {
                            if etag__.is_some() {
                                return Err(serde::de::Error::duplicate_field("etag"));
                            }
                            etag__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Teams => {
                            if teams__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teams"));
                            }
                            teams__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamCount => {
                            if team_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamCount"));
                            }
                            team_count__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TeamDirectory {
                    etag: etag__.unwrap_or_default(),
                    teams: teams__.unwrap_or_default(),
                    team_count: team_count__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.TeamDirectory", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TeamMember {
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
        if !self.principal.is_empty() {
            len += 1;
        }
        if !self.username.is_empty() {
            len += 1;
        }
        if self.can_hold_handle {
            len += 1;
        }
        if self.explicit {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.TeamMember", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.principal.is_empty() {
            struct_ser.serialize_field("principal", &self.principal)?;
        }
        if !self.username.is_empty() {
            struct_ser.serialize_field("username", &self.username)?;
        }
        if self.can_hold_handle {
            struct_ser.serialize_field("can_hold_handle", &self.can_hold_handle)?;
        }
        if self.explicit {
            struct_ser.serialize_field("explicit", &self.explicit)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TeamMember {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "principal",
            "username",
            "can_hold_handle",
            "canHoldHandle",
            "explicit",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Principal,
            Username,
            CanHoldHandle,
            Explicit,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "principal" => Ok(GeneratedField::Principal),
                            "username" => Ok(GeneratedField::Username),
                            "canHoldHandle" | "can_hold_handle" => Ok(GeneratedField::CanHoldHandle),
                            "explicit" => Ok(GeneratedField::Explicit),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TeamMember;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.TeamMember")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TeamMember, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut principal__ = None;
                let mut username__ = None;
                let mut can_hold_handle__ = None;
                let mut explicit__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Principal => {
                            if principal__.is_some() {
                                return Err(serde::de::Error::duplicate_field("principal"));
                            }
                            principal__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Username => {
                            if username__.is_some() {
                                return Err(serde::de::Error::duplicate_field("username"));
                            }
                            username__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CanHoldHandle => {
                            if can_hold_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("canHoldHandle"));
                            }
                            can_hold_handle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Explicit => {
                            if explicit__.is_some() {
                                return Err(serde::de::Error::duplicate_field("explicit"));
                            }
                            explicit__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TeamMember {
                    kind: kind__.unwrap_or_default(),
                    principal: principal__.unwrap_or_default(),
                    username: username__.unwrap_or_default(),
                    can_hold_handle: can_hold_handle__.unwrap_or_default(),
                    explicit: explicit__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.TeamMember", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TeamProfile {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.team_id.is_empty() {
            len += 1;
        }
        if self.profile.is_some() {
            len += 1;
        }
        if self.model_unavailable {
            len += 1;
        }
        if !self.warnings.is_empty() {
            len += 1;
        }
        if !self.held_agents.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.TeamProfile", len)?;
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if let Some(v) = self.profile.as_ref() {
            struct_ser.serialize_field("profile", v)?;
        }
        if self.model_unavailable {
            struct_ser.serialize_field("model_unavailable", &self.model_unavailable)?;
        }
        if !self.warnings.is_empty() {
            struct_ser.serialize_field("warnings", &self.warnings)?;
        }
        if !self.held_agents.is_empty() {
            struct_ser.serialize_field("held_agents", &self.held_agents)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for TeamProfile {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "team_id",
            "teamId",
            "profile",
            "model_unavailable",
            "modelUnavailable",
            "warnings",
            "held_agents",
            "heldAgents",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            TeamId,
            Profile,
            ModelUnavailable,
            Warnings,
            HeldAgents,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "profile" => Ok(GeneratedField::Profile),
                            "modelUnavailable" | "model_unavailable" => Ok(GeneratedField::ModelUnavailable),
                            "warnings" => Ok(GeneratedField::Warnings),
                            "heldAgents" | "held_agents" => Ok(GeneratedField::HeldAgents),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TeamProfile;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.TeamProfile")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TeamProfile, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut team_id__ = None;
                let mut profile__ = None;
                let mut model_unavailable__ = None;
                let mut warnings__ = None;
                let mut held_agents__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Profile => {
                            if profile__.is_some() {
                                return Err(serde::de::Error::duplicate_field("profile"));
                            }
                            profile__ = map_.next_value()?;
                        }
                        GeneratedField::ModelUnavailable => {
                            if model_unavailable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("modelUnavailable"));
                            }
                            model_unavailable__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Warnings => {
                            if warnings__.is_some() {
                                return Err(serde::de::Error::duplicate_field("warnings"));
                            }
                            warnings__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HeldAgents => {
                            if held_agents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("heldAgents"));
                            }
                            held_agents__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TeamProfile {
                    team_id: team_id__.unwrap_or_default(),
                    profile: profile__,
                    model_unavailable: model_unavailable__.unwrap_or_default(),
                    warnings: warnings__.unwrap_or_default(),
                    held_agents: held_agents__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.TeamProfile", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for TeamRecord {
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
        if !self.slug.is_empty() {
            len += 1;
        }
        if !self.display_name.is_empty() {
            len += 1;
        }
        if !self.sharkfin_handle.is_empty() {
            len += 1;
        }
        if self.roles_locked {
            len += 1;
        }
        if !self.memory.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.TeamRecord", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.slug.is_empty() {
            struct_ser.serialize_field("slug", &self.slug)?;
        }
        if !self.display_name.is_empty() {
            struct_ser.serialize_field("display_name", &self.display_name)?;
        }
        if !self.sharkfin_handle.is_empty() {
            struct_ser.serialize_field("sharkfin_handle", &self.sharkfin_handle)?;
        }
        if self.roles_locked {
            struct_ser.serialize_field("roles_locked", &self.roles_locked)?;
        }
        if !self.memory.is_empty() {
            struct_ser.serialize_field("memory", &self.memory)?;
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
impl<'de> serde::Deserialize<'de> for TeamRecord {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "ID",
            "name",
            "Name",
            "slug",
            "Slug",
            "display_name",
            "DisplayName",
            "sharkfin_handle",
            "SharkfinHandle",
            "roles_locked",
            "rolesLocked",
            "memory",
            "created_at",
            "CreatedAt",
            "updated_at",
            "UpdatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            Slug,
            DisplayName,
            SharkfinHandle,
            RolesLocked,
            Memory,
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
                            "ID" | "id" => Ok(GeneratedField::Id),
                            "Name" | "name" => Ok(GeneratedField::Name),
                            "Slug" | "slug" => Ok(GeneratedField::Slug),
                            "DisplayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "SharkfinHandle" | "sharkfin_handle" => Ok(GeneratedField::SharkfinHandle),
                            "rolesLocked" | "roles_locked" => Ok(GeneratedField::RolesLocked),
                            "memory" => Ok(GeneratedField::Memory),
                            "CreatedAt" | "created_at" => Ok(GeneratedField::CreatedAt),
                            "UpdatedAt" | "updated_at" => Ok(GeneratedField::UpdatedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = TeamRecord;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.TeamRecord")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<TeamRecord, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut slug__ = None;
                let mut display_name__ = None;
                let mut sharkfin_handle__ = None;
                let mut roles_locked__ = None;
                let mut memory__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ID"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Slug => {
                            if slug__.is_some() {
                                return Err(serde::de::Error::duplicate_field("Slug"));
                            }
                            slug__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("DisplayName"));
                            }
                            display_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SharkfinHandle => {
                            if sharkfin_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("SharkfinHandle"));
                            }
                            sharkfin_handle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RolesLocked => {
                            if roles_locked__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rolesLocked"));
                            }
                            roles_locked__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Memory => {
                            if memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memory"));
                            }
                            memory__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreatedAt => {
                            if created_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("CreatedAt"));
                            }
                            created_at__ = map_.next_value()?;
                        }
                        GeneratedField::UpdatedAt => {
                            if updated_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("UpdatedAt"));
                            }
                            updated_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(TeamRecord {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    slug: slug__.unwrap_or_default(),
                    display_name: display_name__.unwrap_or_default(),
                    sharkfin_handle: sharkfin_handle__.unwrap_or_default(),
                    roles_locked: roles_locked__.unwrap_or_default(),
                    memory: memory__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.TeamRecord", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ToolAccount {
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
        if !self.tool.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        if self.credential_source.is_some() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ToolAccount", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.tool.is_empty() {
            struct_ser.serialize_field("tool", &self.tool)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if let Some(v) = self.credential_source.as_ref() {
            struct_ser.serialize_field("credential_source", v)?;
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
impl<'de> serde::Deserialize<'de> for ToolAccount {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "tool",
            "name",
            "description",
            "credential_source",
            "credentialSource",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Tool,
            Name,
            Description,
            CredentialSource,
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
                            "tool" => Ok(GeneratedField::Tool),
                            "name" => Ok(GeneratedField::Name),
                            "description" => Ok(GeneratedField::Description),
                            "credentialSource" | "credential_source" => Ok(GeneratedField::CredentialSource),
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
            type Value = ToolAccount;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ToolAccount")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ToolAccount, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut tool__ = None;
                let mut name__ = None;
                let mut description__ = None;
                let mut credential_source__ = None;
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
                        GeneratedField::Tool => {
                            if tool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tool"));
                            }
                            tool__ = Some(map_.next_value()?);
                        }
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
                        GeneratedField::CredentialSource => {
                            if credential_source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialSource"));
                            }
                            credential_source__ = map_.next_value()?;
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
                Ok(ToolAccount {
                    id: id__.unwrap_or_default(),
                    tool: tool__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    credential_source: credential_source__,
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ToolAccount", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ToolBinding {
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
        if !self.tool_account_id.is_empty() {
            len += 1;
        }
        if self.credential_source.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ToolBinding", len)?;
        if !self.tool.is_empty() {
            struct_ser.serialize_field("tool", &self.tool)?;
        }
        if !self.tool_account_id.is_empty() {
            struct_ser.serialize_field("tool_account_id", &self.tool_account_id)?;
        }
        if let Some(v) = self.credential_source.as_ref() {
            struct_ser.serialize_field("credential_source", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ToolBinding {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "tool",
            "tool_account_id",
            "toolAccountId",
            "credential_source",
            "credentialSource",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Tool,
            ToolAccountId,
            CredentialSource,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "toolAccountId" | "tool_account_id" => Ok(GeneratedField::ToolAccountId),
                            "credentialSource" | "credential_source" => Ok(GeneratedField::CredentialSource),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ToolBinding;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ToolBinding")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ToolBinding, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut tool__ = None;
                let mut tool_account_id__ = None;
                let mut credential_source__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Tool => {
                            if tool__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tool"));
                            }
                            tool__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ToolAccountId => {
                            if tool_account_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolAccountId"));
                            }
                            tool_account_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CredentialSource => {
                            if credential_source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("credentialSource"));
                            }
                            credential_source__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ToolBinding {
                    tool: tool__.unwrap_or_default(),
                    tool_account_id: tool_account_id__.unwrap_or_default(),
                    credential_source: credential_source__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ToolBinding", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ToolCredentialSource {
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
        if !self.r#ref.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ToolCredentialSource", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.r#ref.is_empty() {
            struct_ser.serialize_field("ref", &self.r#ref)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ToolCredentialSource {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "ref",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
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
                            "kind" => Ok(GeneratedField::Kind),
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
            type Value = ToolCredentialSource;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ToolCredentialSource")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ToolCredentialSource, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut r#ref__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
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
                Ok(ToolCredentialSource {
                    kind: kind__.unwrap_or_default(),
                    r#ref: r#ref__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ToolCredentialSource", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ToolGrant {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.tool_account_id.is_empty() {
            len += 1;
        }
        if !self.agent_id.is_empty() {
            len += 1;
        }
        if !self.granted_by.is_empty() {
            len += 1;
        }
        if self.granted_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.ToolGrant", len)?;
        if !self.tool_account_id.is_empty() {
            struct_ser.serialize_field("tool_account_id", &self.tool_account_id)?;
        }
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.granted_by.is_empty() {
            struct_ser.serialize_field("granted_by", &self.granted_by)?;
        }
        if let Some(v) = self.granted_at.as_ref() {
            struct_ser.serialize_field("granted_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ToolGrant {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "tool_account_id",
            "toolAccountId",
            "agent_id",
            "agentId",
            "granted_by",
            "grantedBy",
            "granted_at",
            "grantedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ToolAccountId,
            AgentId,
            GrantedBy,
            GrantedAt,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "toolAccountId" | "tool_account_id" => Ok(GeneratedField::ToolAccountId),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "grantedBy" | "granted_by" => Ok(GeneratedField::GrantedBy),
                            "grantedAt" | "granted_at" => Ok(GeneratedField::GrantedAt),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ToolGrant;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.ToolGrant")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ToolGrant, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut tool_account_id__ = None;
                let mut agent_id__ = None;
                let mut granted_by__ = None;
                let mut granted_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ToolAccountId => {
                            if tool_account_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolAccountId"));
                            }
                            tool_account_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::GrantedBy => {
                            if granted_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("grantedBy"));
                            }
                            granted_by__ = Some(map_.next_value()?);
                        }
                        GeneratedField::GrantedAt => {
                            if granted_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("grantedAt"));
                            }
                            granted_at__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ToolGrant {
                    tool_account_id: tool_account_id__.unwrap_or_default(),
                    agent_id: agent_id__.unwrap_or_default(),
                    granted_by: granted_by__.unwrap_or_default(),
                    granted_at: granted_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.ToolGrant", FIELDS, GeneratedVisitor)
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
impl serde::Serialize for UpdateAgentRequest {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if !self.runtime.is_empty() {
            len += 1;
        }
        if self.lead_id.is_some() {
            len += 1;
        }
        if self.nexus_vm_id.is_some() {
            len += 1;
        }
        if self.tool_set.is_some() {
            len += 1;
        }
        if self.project.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.UpdateAgentRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if !self.runtime.is_empty() {
            struct_ser.serialize_field("runtime", &self.runtime)?;
        }
        if let Some(v) = self.lead_id.as_ref() {
            struct_ser.serialize_field("lead_id", v)?;
        }
        if let Some(v) = self.nexus_vm_id.as_ref() {
            struct_ser.serialize_field("nexus_vm_id", v)?;
        }
        if let Some(v) = self.tool_set.as_ref() {
            struct_ser.serialize_field("tool_set", v)?;
        }
        if let Some(v) = self.project.as_ref() {
            struct_ser.serialize_field("project", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateAgentRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "team_id",
            "teamId",
            "model",
            "runtime",
            "lead_id",
            "leadId",
            "nexus_vm_id",
            "nexusVmId",
            "tool_set",
            "toolSet",
            "project",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            TeamId,
            Model,
            Runtime,
            LeadId,
            NexusVmId,
            ToolSet,
            Project,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "model" => Ok(GeneratedField::Model),
                            "runtime" => Ok(GeneratedField::Runtime),
                            "leadId" | "lead_id" => Ok(GeneratedField::LeadId),
                            "nexusVmId" | "nexus_vm_id" => Ok(GeneratedField::NexusVmId),
                            "toolSet" | "tool_set" => Ok(GeneratedField::ToolSet),
                            "project" => Ok(GeneratedField::Project),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateAgentRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.UpdateAgentRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateAgentRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut team_id__ = None;
                let mut model__ = None;
                let mut runtime__ = None;
                let mut lead_id__ = None;
                let mut nexus_vm_id__ = None;
                let mut tool_set__ = None;
                let mut project__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Runtime => {
                            if runtime__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runtime"));
                            }
                            runtime__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LeadId => {
                            if lead_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("leadId"));
                            }
                            lead_id__ = map_.next_value()?;
                        }
                        GeneratedField::NexusVmId => {
                            if nexus_vm_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nexusVmId"));
                            }
                            nexus_vm_id__ = map_.next_value()?;
                        }
                        GeneratedField::ToolSet => {
                            if tool_set__.is_some() {
                                return Err(serde::de::Error::duplicate_field("toolSet"));
                            }
                            tool_set__ = map_.next_value()?;
                        }
                        GeneratedField::Project => {
                            if project__.is_some() {
                                return Err(serde::de::Error::duplicate_field("project"));
                            }
                            project__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateAgentRequest {
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    runtime: runtime__.unwrap_or_default(),
                    lead_id: lead_id__,
                    nexus_vm_id: nexus_vm_id__,
                    tool_set: tool_set__,
                    project: project__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.UpdateAgentRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateProjectRequest {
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
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.memory.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.UpdateProjectRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.memory.is_empty() {
            struct_ser.serialize_field("memory", &self.memory)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateProjectRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "team_id",
            "teamId",
            "memory",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            TeamId,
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
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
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
            type Value = UpdateProjectRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.UpdateProjectRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateProjectRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut team_id__ = None;
                let mut memory__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Memory => {
                            if memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memory"));
                            }
                            memory__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateProjectRequest {
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    memory: memory__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.UpdateProjectRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateTaskRequest {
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
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if self.agent_id.is_some() {
            len += 1;
        }
        if !self.flow_task_ref.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.UpdateTaskRequest", len)?;
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if let Some(v) = self.agent_id.as_ref() {
            struct_ser.serialize_field("agent_id", v)?;
        }
        if !self.flow_task_ref.is_empty() {
            struct_ser.serialize_field("flow_task_ref", &self.flow_task_ref)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateTaskRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "title",
            "description",
            "status",
            "agent_id",
            "agentId",
            "flow_task_ref",
            "flowTaskRef",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Title,
            Description,
            Status,
            AgentId,
            FlowTaskRef,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "description" => Ok(GeneratedField::Description),
                            "status" => Ok(GeneratedField::Status),
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "flowTaskRef" | "flow_task_ref" => Ok(GeneratedField::FlowTaskRef),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateTaskRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.UpdateTaskRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateTaskRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut title__ = None;
                let mut description__ = None;
                let mut status__ = None;
                let mut agent_id__ = None;
                let mut flow_task_ref__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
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
                            agent_id__ = map_.next_value()?;
                        }
                        GeneratedField::FlowTaskRef => {
                            if flow_task_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("flowTaskRef"));
                            }
                            flow_task_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateTaskRequest {
                    title: title__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    agent_id: agent_id__,
                    flow_task_ref: flow_task_ref__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.UpdateTaskRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UpdateTeamRequest {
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
        if self.display_name.is_some() {
            len += 1;
        }
        if self.sharkfin_handle.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.UpdateTeamRequest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.display_name.as_ref() {
            struct_ser.serialize_field("display_name", v)?;
        }
        if let Some(v) = self.sharkfin_handle.as_ref() {
            struct_ser.serialize_field("sharkfin_handle", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UpdateTeamRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "display_name",
            "displayName",
            "sharkfin_handle",
            "sharkfinHandle",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            DisplayName,
            SharkfinHandle,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "displayName" | "display_name" => Ok(GeneratedField::DisplayName),
                            "sharkfinHandle" | "sharkfin_handle" => Ok(GeneratedField::SharkfinHandle),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UpdateTeamRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.UpdateTeamRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UpdateTeamRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut display_name__ = None;
                let mut sharkfin_handle__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DisplayName => {
                            if display_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("displayName"));
                            }
                            display_name__ = map_.next_value()?;
                        }
                        GeneratedField::SharkfinHandle => {
                            if sharkfin_handle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sharkfinHandle"));
                            }
                            sharkfin_handle__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(UpdateTeamRequest {
                    name: name__.unwrap_or_default(),
                    display_name: display_name__,
                    sharkfin_handle: sharkfin_handle__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.UpdateTeamRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VerifiedProfile {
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
        if !self.preset.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.VerifiedProfile", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.preset.is_empty() {
            struct_ser.serialize_field("preset", &self.preset)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VerifiedProfile {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "preset",
            "model",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            Preset,
            Model,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "preset" => Ok(GeneratedField::Preset),
                            "model" => Ok(GeneratedField::Model),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VerifiedProfile;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.VerifiedProfile")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VerifiedProfile, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut preset__ = None;
                let mut model__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Preset => {
                            if preset__.is_some() {
                                return Err(serde::de::Error::duplicate_field("preset"));
                            }
                            preset__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VerifiedProfile {
                    account: account__.unwrap_or_default(),
                    preset: preset__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.VerifiedProfile", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmResize {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.from.is_some() {
            len += 1;
        }
        if self.to.is_some() {
            len += 1;
        }
        if !self.resize_failed.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.VmResize", len)?;
        if let Some(v) = self.from.as_ref() {
            struct_ser.serialize_field("from", v)?;
        }
        if let Some(v) = self.to.as_ref() {
            struct_ser.serialize_field("to", v)?;
        }
        if !self.resize_failed.is_empty() {
            struct_ser.serialize_field("resize_failed", &self.resize_failed)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmResize {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "from",
            "to",
            "resize_failed",
            "resizeFailed",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            From,
            To,
            ResizeFailed,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "from" => Ok(GeneratedField::From),
                            "to" => Ok(GeneratedField::To),
                            "resizeFailed" | "resize_failed" => Ok(GeneratedField::ResizeFailed),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VmResize;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.VmResize")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmResize, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut from__ = None;
                let mut to__ = None;
                let mut resize_failed__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::From => {
                            if from__.is_some() {
                                return Err(serde::de::Error::duplicate_field("from"));
                            }
                            from__ = map_.next_value()?;
                        }
                        GeneratedField::To => {
                            if to__.is_some() {
                                return Err(serde::de::Error::duplicate_field("to"));
                            }
                            to__ = map_.next_value()?;
                        }
                        GeneratedField::ResizeFailed => {
                            if resize_failed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resizeFailed"));
                            }
                            resize_failed__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(VmResize {
                    from: from__,
                    to: to__,
                    resize_failed: resize_failed__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.VmResize", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VmSize {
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
        if self.memory_gib != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.VmSize", len)?;
        if self.cores != 0 {
            struct_ser.serialize_field("cores", &self.cores)?;
        }
        if self.memory_gib != 0 {
            struct_ser.serialize_field("memory_gib", &self.memory_gib)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VmSize {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "cores",
            "memory_gib",
            "memoryGib",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Cores,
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
            type Value = VmSize;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.VmSize")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VmSize, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut cores__ = None;
                let mut memory_gib__ = None;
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
                Ok(VmSize {
                    cores: cores__.unwrap_or_default(),
                    memory_gib: memory_gib__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.VmSize", FIELDS, GeneratedVisitor)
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
        if !self.hold_check.is_empty() {
            len += 1;
        }
        if !self.hold_id.is_empty() {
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
        if !self.hold_check.is_empty() {
            struct_ser.serialize_field("hold_check", &self.hold_check)?;
        }
        if !self.hold_id.is_empty() {
            struct_ser.serialize_field("hold_id", &self.hold_id)?;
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
            "hold_check",
            "holdCheck",
            "hold_id",
            "holdId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Status,
            AgentId,
            NexusVmId,
            Recreated,
            RetryAfterSeconds,
            Error,
            HoldCheck,
            HoldId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "holdCheck" | "hold_check" => Ok(GeneratedField::HoldCheck),
                            "holdId" | "hold_id" => Ok(GeneratedField::HoldId),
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
                let mut hold_check__ = None;
                let mut hold_id__ = None;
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
                        GeneratedField::HoldCheck => {
                            if hold_check__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdCheck"));
                            }
                            hold_check__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HoldId => {
                            if hold_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("holdId"));
                            }
                            hold_id__ = Some(map_.next_value()?);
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
                    hold_check: hold_check__.unwrap_or_default(),
                    hold_id: hold_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.WakeAgentResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WakeDrive {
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
        if self.read_only {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.WakeDrive", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if self.read_only {
            struct_ser.serialize_field("read_only", &self.read_only)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WakeDrive {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "read_only",
            "readOnly",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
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
                            "id" => Ok(GeneratedField::Id),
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
            type Value = WakeDrive;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.WakeDrive")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WakeDrive, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut read_only__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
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
                Ok(WakeDrive {
                    id: id__.unwrap_or_default(),
                    read_only: read_only__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.WakeDrive", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WakeSpec {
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
        if !self.node_url.is_empty() {
            len += 1;
        }
        if !self.node_id.is_empty() {
            len += 1;
        }
        if !self.vm_name.is_empty() {
            len += 1;
        }
        if !self.state_drive.is_empty() {
            len += 1;
        }
        if !self.secrets_drive.is_empty() {
            len += 1;
        }
        if self.secrets_drive_read_only {
            len += 1;
        }
        if !self.drives.is_empty() {
            len += 1;
        }
        if !self.shares.is_empty() {
            len += 1;
        }
        if !self.network_id.is_empty() {
            len += 1;
        }
        if self.cores != 0 {
            len += 1;
        }
        if self.memory_gib != 0 {
            len += 1;
        }
        if !self.root_size.is_empty() {
            len += 1;
        }
        if !self.tags.is_empty() {
            len += 1;
        }
        if !self.runs_as.is_empty() {
            len += 1;
        }
        if !self.env.is_empty() {
            len += 1;
        }
        if !self.restart_policy.is_empty() {
            len += 1;
        }
        if self.max_idle_minutes != 0 {
            len += 1;
        }
        if self.max_duration_minutes != 0 {
            len += 1;
        }
        if self.stopped_ttl_sec != 0 {
            len += 1;
        }
        if !self.updated_by.is_empty() {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        if self.updated_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.hive.v1.WakeSpec", len)?;
        if !self.agent_id.is_empty() {
            struct_ser.serialize_field("agent_id", &self.agent_id)?;
        }
        if !self.node_url.is_empty() {
            struct_ser.serialize_field("node_url", &self.node_url)?;
        }
        if !self.node_id.is_empty() {
            struct_ser.serialize_field("node_id", &self.node_id)?;
        }
        if !self.vm_name.is_empty() {
            struct_ser.serialize_field("vm_name", &self.vm_name)?;
        }
        if !self.state_drive.is_empty() {
            struct_ser.serialize_field("state_drive", &self.state_drive)?;
        }
        if !self.secrets_drive.is_empty() {
            struct_ser.serialize_field("secrets_drive", &self.secrets_drive)?;
        }
        if self.secrets_drive_read_only {
            struct_ser.serialize_field("secrets_drive_read_only", &self.secrets_drive_read_only)?;
        }
        if !self.drives.is_empty() {
            struct_ser.serialize_field("drives", &self.drives)?;
        }
        if !self.shares.is_empty() {
            struct_ser.serialize_field("shares", &self.shares)?;
        }
        if !self.network_id.is_empty() {
            struct_ser.serialize_field("network_id", &self.network_id)?;
        }
        if self.cores != 0 {
            struct_ser.serialize_field("cores", &self.cores)?;
        }
        if self.memory_gib != 0 {
            struct_ser.serialize_field("memory_gib", &self.memory_gib)?;
        }
        if !self.root_size.is_empty() {
            struct_ser.serialize_field("root_size", &self.root_size)?;
        }
        if !self.tags.is_empty() {
            struct_ser.serialize_field("tags", &self.tags)?;
        }
        if !self.runs_as.is_empty() {
            struct_ser.serialize_field("runs_as", &self.runs_as)?;
        }
        if !self.env.is_empty() {
            struct_ser.serialize_field("env", &self.env)?;
        }
        if !self.restart_policy.is_empty() {
            struct_ser.serialize_field("restart_policy", &self.restart_policy)?;
        }
        if self.max_idle_minutes != 0 {
            struct_ser.serialize_field("max_idle_minutes", &self.max_idle_minutes)?;
        }
        if self.max_duration_minutes != 0 {
            struct_ser.serialize_field("max_duration_minutes", &self.max_duration_minutes)?;
        }
        if self.stopped_ttl_sec != 0 {
            struct_ser.serialize_field("stopped_ttl_sec", &self.stopped_ttl_sec)?;
        }
        if !self.updated_by.is_empty() {
            struct_ser.serialize_field("updated_by", &self.updated_by)?;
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
impl<'de> serde::Deserialize<'de> for WakeSpec {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "agent_id",
            "agentId",
            "node_url",
            "nodeUrl",
            "node_id",
            "nodeId",
            "vm_name",
            "vmName",
            "state_drive",
            "stateDrive",
            "secrets_drive",
            "secretsDrive",
            "secrets_drive_read_only",
            "secretsDriveReadOnly",
            "drives",
            "shares",
            "network_id",
            "networkId",
            "cores",
            "memory_gib",
            "memoryGib",
            "root_size",
            "rootSize",
            "tags",
            "runs_as",
            "runsAs",
            "env",
            "restart_policy",
            "restartPolicy",
            "max_idle_minutes",
            "maxIdleMinutes",
            "max_duration_minutes",
            "maxDurationMinutes",
            "stopped_ttl_sec",
            "stoppedTtlSec",
            "updated_by",
            "updatedBy",
            "created_at",
            "createdAt",
            "updated_at",
            "updatedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            AgentId,
            NodeUrl,
            NodeId,
            VmName,
            StateDrive,
            SecretsDrive,
            SecretsDriveReadOnly,
            Drives,
            Shares,
            NetworkId,
            Cores,
            MemoryGib,
            RootSize,
            Tags,
            RunsAs,
            Env,
            RestartPolicy,
            MaxIdleMinutes,
            MaxDurationMinutes,
            StoppedTtlSec,
            UpdatedBy,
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
                            "agentId" | "agent_id" => Ok(GeneratedField::AgentId),
                            "nodeUrl" | "node_url" => Ok(GeneratedField::NodeUrl),
                            "nodeId" | "node_id" => Ok(GeneratedField::NodeId),
                            "vmName" | "vm_name" => Ok(GeneratedField::VmName),
                            "stateDrive" | "state_drive" => Ok(GeneratedField::StateDrive),
                            "secretsDrive" | "secrets_drive" => Ok(GeneratedField::SecretsDrive),
                            "secretsDriveReadOnly" | "secrets_drive_read_only" => Ok(GeneratedField::SecretsDriveReadOnly),
                            "drives" => Ok(GeneratedField::Drives),
                            "shares" => Ok(GeneratedField::Shares),
                            "networkId" | "network_id" => Ok(GeneratedField::NetworkId),
                            "cores" => Ok(GeneratedField::Cores),
                            "memoryGib" | "memory_gib" => Ok(GeneratedField::MemoryGib),
                            "rootSize" | "root_size" => Ok(GeneratedField::RootSize),
                            "tags" => Ok(GeneratedField::Tags),
                            "runsAs" | "runs_as" => Ok(GeneratedField::RunsAs),
                            "env" => Ok(GeneratedField::Env),
                            "restartPolicy" | "restart_policy" => Ok(GeneratedField::RestartPolicy),
                            "maxIdleMinutes" | "max_idle_minutes" => Ok(GeneratedField::MaxIdleMinutes),
                            "maxDurationMinutes" | "max_duration_minutes" => Ok(GeneratedField::MaxDurationMinutes),
                            "stoppedTtlSec" | "stopped_ttl_sec" => Ok(GeneratedField::StoppedTtlSec),
                            "updatedBy" | "updated_by" => Ok(GeneratedField::UpdatedBy),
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
            type Value = WakeSpec;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.hive.v1.WakeSpec")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WakeSpec, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut agent_id__ = None;
                let mut node_url__ = None;
                let mut node_id__ = None;
                let mut vm_name__ = None;
                let mut state_drive__ = None;
                let mut secrets_drive__ = None;
                let mut secrets_drive_read_only__ = None;
                let mut drives__ = None;
                let mut shares__ = None;
                let mut network_id__ = None;
                let mut cores__ = None;
                let mut memory_gib__ = None;
                let mut root_size__ = None;
                let mut tags__ = None;
                let mut runs_as__ = None;
                let mut env__ = None;
                let mut restart_policy__ = None;
                let mut max_idle_minutes__ = None;
                let mut max_duration_minutes__ = None;
                let mut stopped_ttl_sec__ = None;
                let mut updated_by__ = None;
                let mut created_at__ = None;
                let mut updated_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::AgentId => {
                            if agent_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentId"));
                            }
                            agent_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeUrl => {
                            if node_url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeUrl"));
                            }
                            node_url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NodeId => {
                            if node_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodeId"));
                            }
                            node_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VmName => {
                            if vm_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vmName"));
                            }
                            vm_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StateDrive => {
                            if state_drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stateDrive"));
                            }
                            state_drive__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretsDrive => {
                            if secrets_drive__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretsDrive"));
                            }
                            secrets_drive__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SecretsDriveReadOnly => {
                            if secrets_drive_read_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("secretsDriveReadOnly"));
                            }
                            secrets_drive_read_only__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Drives => {
                            if drives__.is_some() {
                                return Err(serde::de::Error::duplicate_field("drives"));
                            }
                            drives__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Shares => {
                            if shares__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shares"));
                            }
                            shares__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NetworkId => {
                            if network_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("networkId"));
                            }
                            network_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Cores => {
                            if cores__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cores"));
                            }
                            cores__ = 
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
                        GeneratedField::RootSize => {
                            if root_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("rootSize"));
                            }
                            root_size__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tags => {
                            if tags__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tags"));
                            }
                            tags__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RunsAs => {
                            if runs_as__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runsAs"));
                            }
                            runs_as__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Env => {
                            if env__.is_some() {
                                return Err(serde::de::Error::duplicate_field("env"));
                            }
                            env__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::RestartPolicy => {
                            if restart_policy__.is_some() {
                                return Err(serde::de::Error::duplicate_field("restartPolicy"));
                            }
                            restart_policy__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MaxIdleMinutes => {
                            if max_idle_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxIdleMinutes"));
                            }
                            max_idle_minutes__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::MaxDurationMinutes => {
                            if max_duration_minutes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("maxDurationMinutes"));
                            }
                            max_duration_minutes__ = 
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
                        GeneratedField::UpdatedBy => {
                            if updated_by__.is_some() {
                                return Err(serde::de::Error::duplicate_field("updatedBy"));
                            }
                            updated_by__ = Some(map_.next_value()?);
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
                Ok(WakeSpec {
                    agent_id: agent_id__.unwrap_or_default(),
                    node_url: node_url__.unwrap_or_default(),
                    node_id: node_id__.unwrap_or_default(),
                    vm_name: vm_name__.unwrap_or_default(),
                    state_drive: state_drive__.unwrap_or_default(),
                    secrets_drive: secrets_drive__.unwrap_or_default(),
                    secrets_drive_read_only: secrets_drive_read_only__.unwrap_or_default(),
                    drives: drives__.unwrap_or_default(),
                    shares: shares__.unwrap_or_default(),
                    network_id: network_id__.unwrap_or_default(),
                    cores: cores__.unwrap_or_default(),
                    memory_gib: memory_gib__.unwrap_or_default(),
                    root_size: root_size__.unwrap_or_default(),
                    tags: tags__.unwrap_or_default(),
                    runs_as: runs_as__.unwrap_or_default(),
                    env: env__.unwrap_or_default(),
                    restart_policy: restart_policy__.unwrap_or_default(),
                    max_idle_minutes: max_idle_minutes__.unwrap_or_default(),
                    max_duration_minutes: max_duration_minutes__.unwrap_or_default(),
                    stopped_ttl_sec: stopped_ttl_sec__.unwrap_or_default(),
                    updated_by: updated_by__.unwrap_or_default(),
                    created_at: created_at__,
                    updated_at: updated_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.hive.v1.WakeSpec", FIELDS, GeneratedVisitor)
    }
}
