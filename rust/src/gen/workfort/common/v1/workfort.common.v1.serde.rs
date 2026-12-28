// @generated
impl serde::Serialize for ActingPrincipalKind {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "ACTING_PRINCIPAL_KIND_UNSPECIFIED",
            Self::Human => "ACTING_PRINCIPAL_KIND_HUMAN",
            Self::Agent => "ACTING_PRINCIPAL_KIND_AGENT",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ActingPrincipalKind {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ACTING_PRINCIPAL_KIND_UNSPECIFIED",
            "ACTING_PRINCIPAL_KIND_HUMAN",
            "ACTING_PRINCIPAL_KIND_AGENT",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ActingPrincipalKind;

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
                    "ACTING_PRINCIPAL_KIND_UNSPECIFIED" => Ok(ActingPrincipalKind::Unspecified),
                    "ACTING_PRINCIPAL_KIND_HUMAN" => Ok(ActingPrincipalKind::Human),
                    "ACTING_PRINCIPAL_KIND_AGENT" => Ok(ActingPrincipalKind::Agent),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ActorRef {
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
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.subject.is_empty() {
            len += 1;
        }
        if self.issuer.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.ActorRef", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.username.is_empty() {
            struct_ser.serialize_field("username", &self.username)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.subject.is_empty() {
            struct_ser.serialize_field("subject", &self.subject)?;
        }
        if let Some(v) = self.issuer.as_ref() {
            struct_ser.serialize_field("issuer", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ActorRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "username",
            "kind",
            "subject",
            "issuer",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Username,
            Kind,
            Subject,
            Issuer,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "kind" => Ok(GeneratedField::Kind),
                            "subject" => Ok(GeneratedField::Subject),
                            "issuer" => Ok(GeneratedField::Issuer),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ActorRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.ActorRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ActorRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut username__ = None;
                let mut kind__ = None;
                let mut subject__ = None;
                let mut issuer__ = None;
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
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Subject => {
                            if subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subject"));
                            }
                            subject__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Issuer => {
                            if issuer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("issuer"));
                            }
                            issuer__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ActorRef {
                    id: id__.unwrap_or_default(),
                    username: username__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    subject: subject__.unwrap_or_default(),
                    issuer: issuer__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.ActorRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentAttempt {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.attempt.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.AgentAttempt", len)?;
        if let Some(v) = self.attempt.as_ref() {
            match v {
                agent_attempt::Attempt::Worker(v) => {
                    struct_ser.serialize_field("worker", v)?;
                }
                agent_attempt::Attempt::Agent(v) => {
                    struct_ser.serialize_field("agent", v)?;
                }
            }
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentAttempt {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "worker",
            "agent",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Worker,
            Agent,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "worker" => Ok(GeneratedField::Worker),
                            "agent" => Ok(GeneratedField::Agent),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentAttempt;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.AgentAttempt")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentAttempt, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut attempt__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Worker => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("worker"));
                            }
                            attempt__ = map_.next_value::<::std::option::Option<_>>()?.map(agent_attempt::Attempt::Worker)
;
                        }
                        GeneratedField::Agent => {
                            if attempt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agent"));
                            }
                            attempt__ = map_.next_value::<::std::option::Option<_>>()?.map(agent_attempt::Attempt::Agent)
;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentAttempt {
                    attempt: attempt__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.AgentAttempt", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AgentRef {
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
        if !self.project_id.is_empty() {
            len += 1;
        }
        if !self.role_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.AgentRef", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.project_id.is_empty() {
            struct_ser.serialize_field("project_id", &self.project_id)?;
        }
        if !self.role_id.is_empty() {
            struct_ser.serialize_field("role_id", &self.role_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for AgentRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "name",
            "project_id",
            "projectId",
            "role_id",
            "roleId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Name,
            ProjectId,
            RoleId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "projectId" | "project_id" => Ok(GeneratedField::ProjectId),
                            "roleId" | "role_id" => Ok(GeneratedField::RoleId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AgentRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.AgentRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<AgentRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut name__ = None;
                let mut project_id__ = None;
                let mut role_id__ = None;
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
                        GeneratedField::ProjectId => {
                            if project_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("projectId"));
                            }
                            project_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RoleId => {
                            if role_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("roleId"));
                            }
                            role_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(AgentRef {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    project_id: project_id__.unwrap_or_default(),
                    role_id: role_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.AgentRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for AudienceScope {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "AUDIENCE_SCOPE_UNSPECIFIED",
            Self::Members => "AUDIENCE_SCOPE_MEMBERS",
            Self::Team => "AUDIENCE_SCOPE_TEAM",
            Self::Fort => "AUDIENCE_SCOPE_FORT",
            Self::Public => "AUDIENCE_SCOPE_PUBLIC",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for AudienceScope {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "AUDIENCE_SCOPE_UNSPECIFIED",
            "AUDIENCE_SCOPE_MEMBERS",
            "AUDIENCE_SCOPE_TEAM",
            "AUDIENCE_SCOPE_FORT",
            "AUDIENCE_SCOPE_PUBLIC",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = AudienceScope;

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
                    "AUDIENCE_SCOPE_UNSPECIFIED" => Ok(AudienceScope::Unspecified),
                    "AUDIENCE_SCOPE_MEMBERS" => Ok(AudienceScope::Members),
                    "AUDIENCE_SCOPE_TEAM" => Ok(AudienceScope::Team),
                    "AUDIENCE_SCOPE_FORT" => Ok(AudienceScope::Fort),
                    "AUDIENCE_SCOPE_PUBLIC" => Ok(AudienceScope::Public),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for BlockedReason {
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
        if !self.field.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.BlockedReason", len)?;
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if !self.field.is_empty() {
            struct_ser.serialize_field("field", &self.field)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for BlockedReason {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "message",
            "field",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            Message,
            Field,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = BlockedReason;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.BlockedReason")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<BlockedReason, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut message__ = None;
                let mut field__ = None;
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
                        GeneratedField::Field => {
                            if field__.is_some() {
                                return Err(serde::de::Error::duplicate_field("field"));
                            }
                            field__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(BlockedReason {
                    code: code__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    field: field__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.BlockedReason", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CommitRef {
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
        if !self.branch.is_empty() {
            len += 1;
        }
        if !self.tag.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.CommitRef", len)?;
        if !self.sha.is_empty() {
            struct_ser.serialize_field("sha", &self.sha)?;
        }
        if !self.branch.is_empty() {
            struct_ser.serialize_field("branch", &self.branch)?;
        }
        if !self.tag.is_empty() {
            struct_ser.serialize_field("tag", &self.tag)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CommitRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sha",
            "branch",
            "tag",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Sha,
            Branch,
            Tag,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "branch" => Ok(GeneratedField::Branch),
                            "tag" => Ok(GeneratedField::Tag),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CommitRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.CommitRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CommitRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut sha__ = None;
                let mut branch__ = None;
                let mut tag__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Sha => {
                            if sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sha"));
                            }
                            sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Branch => {
                            if branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("branch"));
                            }
                            branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tag => {
                            if tag__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tag"));
                            }
                            tag__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CommitRef {
                    sha: sha__.unwrap_or_default(),
                    branch: branch__.unwrap_or_default(),
                    tag: tag__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.CommitRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DelegatedExecutionContext {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.actor_issuer.is_empty() {
            len += 1;
        }
        if !self.actor_subject.is_empty() {
            len += 1;
        }
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.plan_id.is_empty() {
            len += 1;
        }
        if !self.run_id.is_empty() {
            len += 1;
        }
        if !self.step_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.DelegatedExecutionContext", len)?;
        if !self.actor_issuer.is_empty() {
            struct_ser.serialize_field("actor_issuer", &self.actor_issuer)?;
        }
        if !self.actor_subject.is_empty() {
            struct_ser.serialize_field("actor_subject", &self.actor_subject)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.plan_id.is_empty() {
            struct_ser.serialize_field("plan_id", &self.plan_id)?;
        }
        if !self.run_id.is_empty() {
            struct_ser.serialize_field("run_id", &self.run_id)?;
        }
        if !self.step_id.is_empty() {
            struct_ser.serialize_field("step_id", &self.step_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DelegatedExecutionContext {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "actor_issuer",
            "actorIssuer",
            "actor_subject",
            "actorSubject",
            "team_id",
            "teamId",
            "plan_id",
            "planId",
            "run_id",
            "runId",
            "step_id",
            "stepId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ActorIssuer,
            ActorSubject,
            TeamId,
            PlanId,
            RunId,
            StepId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "actorIssuer" | "actor_issuer" => Ok(GeneratedField::ActorIssuer),
                            "actorSubject" | "actor_subject" => Ok(GeneratedField::ActorSubject),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "planId" | "plan_id" => Ok(GeneratedField::PlanId),
                            "runId" | "run_id" => Ok(GeneratedField::RunId),
                            "stepId" | "step_id" => Ok(GeneratedField::StepId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = DelegatedExecutionContext;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.DelegatedExecutionContext")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DelegatedExecutionContext, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut actor_issuer__ = None;
                let mut actor_subject__ = None;
                let mut team_id__ = None;
                let mut plan_id__ = None;
                let mut run_id__ = None;
                let mut step_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ActorIssuer => {
                            if actor_issuer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actorIssuer"));
                            }
                            actor_issuer__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ActorSubject => {
                            if actor_subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actorSubject"));
                            }
                            actor_subject__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PlanId => {
                            if plan_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("planId"));
                            }
                            plan_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RunId => {
                            if run_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("runId"));
                            }
                            run_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::StepId => {
                            if step_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("stepId"));
                            }
                            step_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(DelegatedExecutionContext {
                    actor_issuer: actor_issuer__.unwrap_or_default(),
                    actor_subject: actor_subject__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    plan_id: plan_id__.unwrap_or_default(),
                    run_id: run_id__.unwrap_or_default(),
                    step_id: step_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.DelegatedExecutionContext", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for DelegatedPreviewContext {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.actor_issuer.is_empty() {
            len += 1;
        }
        if !self.actor_subject.is_empty() {
            len += 1;
        }
        if !self.team_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.DelegatedPreviewContext", len)?;
        if !self.actor_issuer.is_empty() {
            struct_ser.serialize_field("actor_issuer", &self.actor_issuer)?;
        }
        if !self.actor_subject.is_empty() {
            struct_ser.serialize_field("actor_subject", &self.actor_subject)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for DelegatedPreviewContext {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "actor_issuer",
            "actorIssuer",
            "actor_subject",
            "actorSubject",
            "team_id",
            "teamId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ActorIssuer,
            ActorSubject,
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
                            "actorIssuer" | "actor_issuer" => Ok(GeneratedField::ActorIssuer),
                            "actorSubject" | "actor_subject" => Ok(GeneratedField::ActorSubject),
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
            type Value = DelegatedPreviewContext;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.DelegatedPreviewContext")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<DelegatedPreviewContext, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut actor_issuer__ = None;
                let mut actor_subject__ = None;
                let mut team_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ActorIssuer => {
                            if actor_issuer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actorIssuer"));
                            }
                            actor_issuer__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ActorSubject => {
                            if actor_subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actorSubject"));
                            }
                            actor_subject__ = Some(map_.next_value()?);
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
                Ok(DelegatedPreviewContext {
                    actor_issuer: actor_issuer__.unwrap_or_default(),
                    actor_subject: actor_subject__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.DelegatedPreviewContext", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Ed25519PublicJwk {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.kty.is_empty() {
            len += 1;
        }
        if !self.crv.is_empty() {
            len += 1;
        }
        if !self.x.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.Ed25519PublicJwk", len)?;
        if !self.kty.is_empty() {
            struct_ser.serialize_field("kty", &self.kty)?;
        }
        if !self.crv.is_empty() {
            struct_ser.serialize_field("crv", &self.crv)?;
        }
        if !self.x.is_empty() {
            struct_ser.serialize_field("x", &self.x)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Ed25519PublicJwk {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kty",
            "crv",
            "x",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kty,
            Crv,
            X,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "kty" => Ok(GeneratedField::Kty),
                            "crv" => Ok(GeneratedField::Crv),
                            "x" => Ok(GeneratedField::X),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Ed25519PublicJwk;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.Ed25519PublicJwk")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Ed25519PublicJwk, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kty__ = None;
                let mut crv__ = None;
                let mut x__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kty => {
                            if kty__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kty"));
                            }
                            kty__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Crv => {
                            if crv__.is_some() {
                                return Err(serde::de::Error::duplicate_field("crv"));
                            }
                            crv__ = Some(map_.next_value()?);
                        }
                        GeneratedField::X => {
                            if x__.is_some() {
                                return Err(serde::de::Error::duplicate_field("x"));
                            }
                            x__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Ed25519PublicJwk {
                    kty: kty__.unwrap_or_default(),
                    crv: crv__.unwrap_or_default(),
                    x: x__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.Ed25519PublicJwk", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for EffectiveAudience {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.scope != 0 {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if !self.summary.is_empty() {
            len += 1;
        }
        if self.human_count != 0 {
            len += 1;
        }
        if self.agent_count != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.EffectiveAudience", len)?;
        if self.scope != 0 {
            let v = AudienceScope::try_from(self.scope)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.scope)))?;
            struct_ser.serialize_field("scope", &v)?;
        }
        if !self.digest.is_empty() {
            struct_ser.serialize_field("digest", &self.digest)?;
        }
        if !self.summary.is_empty() {
            struct_ser.serialize_field("summary", &self.summary)?;
        }
        if self.human_count != 0 {
            struct_ser.serialize_field("human_count", &self.human_count)?;
        }
        if self.agent_count != 0 {
            struct_ser.serialize_field("agent_count", &self.agent_count)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for EffectiveAudience {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "scope",
            "digest",
            "summary",
            "human_count",
            "humanCount",
            "agent_count",
            "agentCount",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Scope,
            Digest,
            Summary,
            HumanCount,
            AgentCount,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "scope" => Ok(GeneratedField::Scope),
                            "digest" => Ok(GeneratedField::Digest),
                            "summary" => Ok(GeneratedField::Summary),
                            "humanCount" | "human_count" => Ok(GeneratedField::HumanCount),
                            "agentCount" | "agent_count" => Ok(GeneratedField::AgentCount),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = EffectiveAudience;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.EffectiveAudience")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<EffectiveAudience, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut scope__ = None;
                let mut digest__ = None;
                let mut summary__ = None;
                let mut human_count__ = None;
                let mut agent_count__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Scope => {
                            if scope__.is_some() {
                                return Err(serde::de::Error::duplicate_field("scope"));
                            }
                            scope__ = Some(map_.next_value::<AudienceScope>()? as i32);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Summary => {
                            if summary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("summary"));
                            }
                            summary__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HumanCount => {
                            if human_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("humanCount"));
                            }
                            human_count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::AgentCount => {
                            if agent_count__.is_some() {
                                return Err(serde::de::Error::duplicate_field("agentCount"));
                            }
                            agent_count__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(EffectiveAudience {
                    scope: scope__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    summary: summary__.unwrap_or_default(),
                    human_count: human_count__.unwrap_or_default(),
                    agent_count: agent_count__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.EffectiveAudience", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for EntityRef {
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
        if !self.url.is_empty() {
            len += 1;
        }
        if !self.status.is_empty() {
            len += 1;
        }
        if !self.subtitle.is_empty() {
            len += 1;
        }
        if !self.tone.is_empty() {
            len += 1;
        }
        if self.diagram.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.EntityRef", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if !self.status.is_empty() {
            struct_ser.serialize_field("status", &self.status)?;
        }
        if !self.subtitle.is_empty() {
            struct_ser.serialize_field("subtitle", &self.subtitle)?;
        }
        if !self.tone.is_empty() {
            struct_ser.serialize_field("tone", &self.tone)?;
        }
        if let Some(v) = self.diagram.as_ref() {
            struct_ser.serialize_field("diagram", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for EntityRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "kind",
            "title",
            "url",
            "status",
            "subtitle",
            "tone",
            "diagram",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Kind,
            Title,
            Url,
            Status,
            Subtitle,
            Tone,
            Diagram,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "title" => Ok(GeneratedField::Title),
                            "url" => Ok(GeneratedField::Url),
                            "status" => Ok(GeneratedField::Status),
                            "subtitle" => Ok(GeneratedField::Subtitle),
                            "tone" => Ok(GeneratedField::Tone),
                            "diagram" => Ok(GeneratedField::Diagram),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = EntityRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.EntityRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<EntityRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut kind__ = None;
                let mut title__ = None;
                let mut url__ = None;
                let mut status__ = None;
                let mut subtitle__ = None;
                let mut tone__ = None;
                let mut diagram__ = None;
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
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Subtitle => {
                            if subtitle__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subtitle"));
                            }
                            subtitle__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Tone => {
                            if tone__.is_some() {
                                return Err(serde::de::Error::duplicate_field("tone"));
                            }
                            tone__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Diagram => {
                            if diagram__.is_some() {
                                return Err(serde::de::Error::duplicate_field("diagram"));
                            }
                            diagram__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(EntityRef {
                    id: id__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    subtitle: subtitle__.unwrap_or_default(),
                    tone: tone__.unwrap_or_default(),
                    diagram: diagram__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.EntityRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for EventMeta {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.source.is_empty() {
            len += 1;
        }
        if !self.subject.is_empty() {
            len += 1;
        }
        if !self.trace_id.is_empty() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.EventMeta", len)?;
        if !self.source.is_empty() {
            struct_ser.serialize_field("source", &self.source)?;
        }
        if !self.subject.is_empty() {
            struct_ser.serialize_field("subject", &self.subject)?;
        }
        if !self.trace_id.is_empty() {
            struct_ser.serialize_field("trace_id", &self.trace_id)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for EventMeta {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "source",
            "subject",
            "trace_id",
            "traceId",
            "metadata",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Source,
            Subject,
            TraceId,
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
                            "source" => Ok(GeneratedField::Source),
                            "subject" => Ok(GeneratedField::Subject),
                            "traceId" | "trace_id" => Ok(GeneratedField::TraceId),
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
            type Value = EventMeta;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.EventMeta")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<EventMeta, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut source__ = None;
                let mut subject__ = None;
                let mut trace_id__ = None;
                let mut metadata__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Source => {
                            if source__.is_some() {
                                return Err(serde::de::Error::duplicate_field("source"));
                            }
                            source__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Subject => {
                            if subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("subject"));
                            }
                            subject__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TraceId => {
                            if trace_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("traceId"));
                            }
                            trace_id__ = Some(map_.next_value()?);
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
                Ok(EventMeta {
                    source: source__.unwrap_or_default(),
                    subject: subject__.unwrap_or_default(),
                    trace_id: trace_id__.unwrap_or_default(),
                    metadata: metadata__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.EventMeta", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for FlowActivityBucket {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "FLOW_ACTIVITY_BUCKET_UNSPECIFIED",
            Self::Zero => "FLOW_ACTIVITY_BUCKET_ZERO",
            Self::OneToFive => "FLOW_ACTIVITY_BUCKET_ONE_TO_FIVE",
            Self::SixToTwenty => "FLOW_ACTIVITY_BUCKET_SIX_TO_TWENTY",
            Self::TwentyOneToHundred => "FLOW_ACTIVITY_BUCKET_TWENTY_ONE_TO_HUNDRED",
            Self::OneHundredOnePlus => "FLOW_ACTIVITY_BUCKET_ONE_HUNDRED_ONE_PLUS",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for FlowActivityBucket {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "FLOW_ACTIVITY_BUCKET_UNSPECIFIED",
            "FLOW_ACTIVITY_BUCKET_ZERO",
            "FLOW_ACTIVITY_BUCKET_ONE_TO_FIVE",
            "FLOW_ACTIVITY_BUCKET_SIX_TO_TWENTY",
            "FLOW_ACTIVITY_BUCKET_TWENTY_ONE_TO_HUNDRED",
            "FLOW_ACTIVITY_BUCKET_ONE_HUNDRED_ONE_PLUS",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = FlowActivityBucket;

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
                    "FLOW_ACTIVITY_BUCKET_UNSPECIFIED" => Ok(FlowActivityBucket::Unspecified),
                    "FLOW_ACTIVITY_BUCKET_ZERO" => Ok(FlowActivityBucket::Zero),
                    "FLOW_ACTIVITY_BUCKET_ONE_TO_FIVE" => Ok(FlowActivityBucket::OneToFive),
                    "FLOW_ACTIVITY_BUCKET_SIX_TO_TWENTY" => Ok(FlowActivityBucket::SixToTwenty),
                    "FLOW_ACTIVITY_BUCKET_TWENTY_ONE_TO_HUNDRED" => Ok(FlowActivityBucket::TwentyOneToHundred),
                    "FLOW_ACTIVITY_BUCKET_ONE_HUNDRED_ONE_PLUS" => Ok(FlowActivityBucket::OneHundredOnePlus),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for MergePolicy {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "MERGE_POLICY_UNSPECIFIED",
            Self::LeadApproves => "MERGE_POLICY_LEAD_APPROVES",
            Self::HumanOnly => "MERGE_POLICY_HUMAN_ONLY",
            Self::UpstreamOnly => "MERGE_POLICY_UPSTREAM_ONLY",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for MergePolicy {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "MERGE_POLICY_UNSPECIFIED",
            "MERGE_POLICY_LEAD_APPROVES",
            "MERGE_POLICY_HUMAN_ONLY",
            "MERGE_POLICY_UPSTREAM_ONLY",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MergePolicy;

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
                    "MERGE_POLICY_UNSPECIFIED" => Ok(MergePolicy::Unspecified),
                    "MERGE_POLICY_LEAD_APPROVES" => Ok(MergePolicy::LeadApproves),
                    "MERGE_POLICY_HUMAN_ONLY" => Ok(MergePolicy::HumanOnly),
                    "MERGE_POLICY_UPSTREAM_ONLY" => Ok(MergePolicy::UpstreamOnly),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for Notification {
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
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.channel_uuid.is_empty() {
            len += 1;
        }
        if !self.channel_type.is_empty() {
            len += 1;
        }
        if !self.from.is_empty() {
            len += 1;
        }
        if !self.from_type.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.urgency.is_empty() {
            len += 1;
        }
        if !self.route.is_empty() {
            len += 1;
        }
        if self.sent_at.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if self.sound.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.Notification", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.channel_uuid.is_empty() {
            struct_ser.serialize_field("channel_uuid", &self.channel_uuid)?;
        }
        if !self.channel_type.is_empty() {
            struct_ser.serialize_field("channel_type", &self.channel_type)?;
        }
        if !self.from.is_empty() {
            struct_ser.serialize_field("from", &self.from)?;
        }
        if !self.from_type.is_empty() {
            struct_ser.serialize_field("from_type", &self.from_type)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.urgency.is_empty() {
            struct_ser.serialize_field("urgency", &self.urgency)?;
        }
        if !self.route.is_empty() {
            struct_ser.serialize_field("route", &self.route)?;
        }
        if let Some(v) = self.sent_at.as_ref() {
            struct_ser.serialize_field("sent_at", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if let Some(v) = self.sound.as_ref() {
            struct_ser.serialize_field("sound", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Notification {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "channel",
            "channel_uuid",
            "channelUuid",
            "channel_type",
            "channelType",
            "from",
            "from_type",
            "fromType",
            "title",
            "body",
            "urgency",
            "route",
            "sent_at",
            "sentAt",
            "metadata",
            "sound",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Channel,
            ChannelUuid,
            ChannelType,
            From,
            FromType,
            Title,
            Body,
            Urgency,
            Route,
            SentAt,
            Metadata,
            Sound,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "channel" => Ok(GeneratedField::Channel),
                            "channelUuid" | "channel_uuid" => Ok(GeneratedField::ChannelUuid),
                            "channelType" | "channel_type" => Ok(GeneratedField::ChannelType),
                            "from" => Ok(GeneratedField::From),
                            "fromType" | "from_type" => Ok(GeneratedField::FromType),
                            "title" => Ok(GeneratedField::Title),
                            "body" => Ok(GeneratedField::Body),
                            "urgency" => Ok(GeneratedField::Urgency),
                            "route" => Ok(GeneratedField::Route),
                            "sentAt" | "sent_at" => Ok(GeneratedField::SentAt),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "sound" => Ok(GeneratedField::Sound),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Notification;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.Notification")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Notification, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut channel__ = None;
                let mut channel_uuid__ = None;
                let mut channel_type__ = None;
                let mut from__ = None;
                let mut from_type__ = None;
                let mut title__ = None;
                let mut body__ = None;
                let mut urgency__ = None;
                let mut route__ = None;
                let mut sent_at__ = None;
                let mut metadata__ = None;
                let mut sound__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelUuid => {
                            if channel_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelUuid"));
                            }
                            channel_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelType => {
                            if channel_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelType"));
                            }
                            channel_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::From => {
                            if from__.is_some() {
                                return Err(serde::de::Error::duplicate_field("from"));
                            }
                            from__ = Some(map_.next_value()?);
                        }
                        GeneratedField::FromType => {
                            if from_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("fromType"));
                            }
                            from_type__ = Some(map_.next_value()?);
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
                        GeneratedField::Urgency => {
                            if urgency__.is_some() {
                                return Err(serde::de::Error::duplicate_field("urgency"));
                            }
                            urgency__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Route => {
                            if route__.is_some() {
                                return Err(serde::de::Error::duplicate_field("route"));
                            }
                            route__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SentAt => {
                            if sent_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sentAt"));
                            }
                            sent_at__ = map_.next_value()?;
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::Sound => {
                            if sound__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sound"));
                            }
                            sound__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Notification {
                    id: id__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    channel_uuid: channel_uuid__.unwrap_or_default(),
                    channel_type: channel_type__.unwrap_or_default(),
                    from: from__.unwrap_or_default(),
                    from_type: from_type__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    urgency: urgency__.unwrap_or_default(),
                    route: route__.unwrap_or_default(),
                    sent_at: sent_at__,
                    metadata: metadata__,
                    sound: sound__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.Notification", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for NotificationDismissed {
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
        if !self.channel.is_empty() {
            len += 1;
        }
        if !self.channel_uuid.is_empty() {
            len += 1;
        }
        if !self.up_to_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.NotificationDismissed", len)?;
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.channel.is_empty() {
            struct_ser.serialize_field("channel", &self.channel)?;
        }
        if !self.channel_uuid.is_empty() {
            struct_ser.serialize_field("channel_uuid", &self.channel_uuid)?;
        }
        if !self.up_to_id.is_empty() {
            struct_ser.serialize_field("up_to_id", &self.up_to_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for NotificationDismissed {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "type",
            "channel",
            "channel_uuid",
            "channelUuid",
            "up_to_id",
            "upToId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
            Channel,
            ChannelUuid,
            UpToId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "channel" => Ok(GeneratedField::Channel),
                            "channelUuid" | "channel_uuid" => Ok(GeneratedField::ChannelUuid),
                            "upToId" | "up_to_id" => Ok(GeneratedField::UpToId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = NotificationDismissed;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.NotificationDismissed")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<NotificationDismissed, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                let mut channel__ = None;
                let mut channel_uuid__ = None;
                let mut up_to_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Channel => {
                            if channel__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channel"));
                            }
                            channel__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChannelUuid => {
                            if channel_uuid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("channelUuid"));
                            }
                            channel_uuid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::UpToId => {
                            if up_to_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upToId"));
                            }
                            up_to_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(NotificationDismissed {
                    r#type: r#type__.unwrap_or_default(),
                    channel: channel__.unwrap_or_default(),
                    channel_uuid: channel_uuid__.unwrap_or_default(),
                    up_to_id: up_to_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.NotificationDismissed", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Problem {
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
        if !self.errors.is_empty() {
            len += 1;
        }
        if !self.code.is_empty() {
            len += 1;
        }
        if !self.check.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.Problem", len)?;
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
        if !self.errors.is_empty() {
            struct_ser.serialize_field("errors", &self.errors)?;
        }
        if !self.code.is_empty() {
            struct_ser.serialize_field("code", &self.code)?;
        }
        if !self.check.is_empty() {
            struct_ser.serialize_field("check", &self.check)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Problem {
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
            "errors",
            "code",
            "check",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
            Title,
            Status,
            Detail,
            Instance,
            Errors,
            Code,
            Check,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "errors" => Ok(GeneratedField::Errors),
                            "code" => Ok(GeneratedField::Code),
                            "check" => Ok(GeneratedField::Check),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Problem;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.Problem")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Problem, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                let mut title__ = None;
                let mut status__ = None;
                let mut detail__ = None;
                let mut instance__ = None;
                let mut errors__ = None;
                let mut code__ = None;
                let mut check__ = None;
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
                        GeneratedField::Errors => {
                            if errors__.is_some() {
                                return Err(serde::de::Error::duplicate_field("errors"));
                            }
                            errors__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Check => {
                            if check__.is_some() {
                                return Err(serde::de::Error::duplicate_field("check"));
                            }
                            check__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(Problem {
                    r#type: r#type__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    status: status__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                    instance: instance__.unwrap_or_default(),
                    errors: errors__.unwrap_or_default(),
                    code: code__.unwrap_or_default(),
                    check: check__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.Problem", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProblemError {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.message.is_empty() {
            len += 1;
        }
        if !self.location.is_empty() {
            len += 1;
        }
        if self.value.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.ProblemError", len)?;
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if !self.location.is_empty() {
            struct_ser.serialize_field("location", &self.location)?;
        }
        if let Some(v) = self.value.as_ref() {
            struct_ser.serialize_field("value", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProblemError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "message",
            "location",
            "value",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Message,
            Location,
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
                            "message" => Ok(GeneratedField::Message),
                            "location" => Ok(GeneratedField::Location),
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
            type Value = ProblemError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.ProblemError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProblemError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut message__ = None;
                let mut location__ = None;
                let mut value__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Location => {
                            if location__.is_some() {
                                return Err(serde::de::Error::duplicate_field("location"));
                            }
                            location__ = Some(map_.next_value()?);
                        }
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
                Ok(ProblemError {
                    message: message__.unwrap_or_default(),
                    location: location__.unwrap_or_default(),
                    value: value__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.ProblemError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProjectRef {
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
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.ProjectRef", len)?;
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
impl<'de> serde::Deserialize<'de> for ProjectRef {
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
            type Value = ProjectRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.ProjectRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProjectRef, V::Error>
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
                Ok(ProjectRef {
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.ProjectRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisionedResource {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.service.is_empty() {
            len += 1;
        }
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if self.create_revision != 0 {
            len += 1;
        }
        if self.created_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.ProvisionedResource", len)?;
        if !self.service.is_empty() {
            struct_ser.serialize_field("service", &self.service)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if self.create_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("create_revision", ToString::to_string(&self.create_revision).as_str())?;
        }
        if let Some(v) = self.created_at.as_ref() {
            struct_ser.serialize_field("created_at", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProvisionedResource {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "service",
            "kind",
            "id",
            "name",
            "url",
            "create_revision",
            "createRevision",
            "created_at",
            "createdAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Service,
            Kind,
            Id,
            Name,
            Url,
            CreateRevision,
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
                            "service" => Ok(GeneratedField::Service),
                            "kind" => Ok(GeneratedField::Kind),
                            "id" => Ok(GeneratedField::Id),
                            "name" => Ok(GeneratedField::Name),
                            "url" => Ok(GeneratedField::Url),
                            "createRevision" | "create_revision" => Ok(GeneratedField::CreateRevision),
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
            type Value = ProvisionedResource;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.ProvisionedResource")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisionedResource, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut service__ = None;
                let mut kind__ = None;
                let mut id__ = None;
                let mut name__ = None;
                let mut url__ = None;
                let mut create_revision__ = None;
                let mut created_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Service => {
                            if service__.is_some() {
                                return Err(serde::de::Error::duplicate_field("service"));
                            }
                            service__ = Some(map_.next_value()?);
                        }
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
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreateRevision => {
                            if create_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createRevision"));
                            }
                            create_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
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
                Ok(ProvisionedResource {
                    service: service__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    create_revision: create_revision__.unwrap_or_default(),
                    created_at: created_at__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.ProvisionedResource", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisioningError {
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
        if !self.operation_id.is_empty() {
            len += 1;
        }
        if !self.current_head_sha.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.ProvisioningError", len)?;
        if self.code != 0 {
            let v = ProvisioningErrorCode::try_from(self.code)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.code)))?;
            struct_ser.serialize_field("code", &v)?;
        }
        if !self.message.is_empty() {
            struct_ser.serialize_field("message", &self.message)?;
        }
        if !self.operation_id.is_empty() {
            struct_ser.serialize_field("operation_id", &self.operation_id)?;
        }
        if !self.current_head_sha.is_empty() {
            struct_ser.serialize_field("current_head_sha", &self.current_head_sha)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ProvisioningError {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "code",
            "message",
            "operation_id",
            "operationId",
            "current_head_sha",
            "currentHeadSha",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Code,
            Message,
            OperationId,
            CurrentHeadSha,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "operationId" | "operation_id" => Ok(GeneratedField::OperationId),
                            "currentHeadSha" | "current_head_sha" => Ok(GeneratedField::CurrentHeadSha),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisioningError;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.ProvisioningError")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ProvisioningError, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut code__ = None;
                let mut message__ = None;
                let mut operation_id__ = None;
                let mut current_head_sha__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Code => {
                            if code__.is_some() {
                                return Err(serde::de::Error::duplicate_field("code"));
                            }
                            code__ = Some(map_.next_value::<ProvisioningErrorCode>()? as i32);
                        }
                        GeneratedField::Message => {
                            if message__.is_some() {
                                return Err(serde::de::Error::duplicate_field("message"));
                            }
                            message__ = Some(map_.next_value()?);
                        }
                        GeneratedField::OperationId => {
                            if operation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("operationId"));
                            }
                            operation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CurrentHeadSha => {
                            if current_head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("currentHeadSha"));
                            }
                            current_head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ProvisioningError {
                    code: code__.unwrap_or_default(),
                    message: message__.unwrap_or_default(),
                    operation_id: operation_id__.unwrap_or_default(),
                    current_head_sha: current_head_sha__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.ProvisioningError", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisioningErrorCode {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "PROVISIONING_ERROR_CODE_UNSPECIFIED",
            Self::IdempotencyConflict => "PROVISIONING_ERROR_CODE_IDEMPOTENCY_CONFLICT",
            Self::ResourceNameTaken => "PROVISIONING_ERROR_CODE_RESOURCE_NAME_TAKEN",
            Self::OperationInProgress => "PROVISIONING_ERROR_CODE_OPERATION_IN_PROGRESS",
            Self::OutcomeUnknown => "PROVISIONING_ERROR_CODE_OUTCOME_UNKNOWN",
            Self::SourceNotPublic => "PROVISIONING_ERROR_CODE_SOURCE_NOT_PUBLIC",
            Self::ImportRefInvalid => "PROVISIONING_ERROR_CODE_IMPORT_REF_INVALID",
            Self::InvalidContext => "PROVISIONING_ERROR_CODE_INVALID_CONTEXT",
            Self::DelegationDenied => "PROVISIONING_ERROR_CODE_DELEGATION_DENIED",
            Self::ResourceChanged => "PROVISIONING_ERROR_CODE_RESOURCE_CHANGED",
            Self::ResourceInUse => "PROVISIONING_ERROR_CODE_RESOURCE_IN_USE",
            Self::PlanExpired => "PROVISIONING_ERROR_CODE_PLAN_EXPIRED",
            Self::PlanConsumed => "PROVISIONING_ERROR_CODE_PLAN_CONSUMED",
            Self::ConfirmationRequired => "PROVISIONING_ERROR_CODE_CONFIRMATION_REQUIRED",
            Self::AudienceUnsupported => "PROVISIONING_ERROR_CODE_AUDIENCE_UNSUPPORTED",
            Self::HeadChanged => "PROVISIONING_ERROR_CODE_HEAD_CHANGED",
            Self::PolicyRevisionStale => "PROVISIONING_ERROR_CODE_POLICY_REVISION_STALE",
            Self::MergePolicyDenied => "PROVISIONING_ERROR_CODE_MERGE_POLICY_DENIED",
            Self::ConsentMissing => "PROVISIONING_ERROR_CODE_CONSENT_MISSING",
            Self::Unavailable => "PROVISIONING_ERROR_CODE_UNAVAILABLE",
            Self::LimitExceeded => "PROVISIONING_ERROR_CODE_LIMIT_EXCEEDED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ProvisioningErrorCode {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "PROVISIONING_ERROR_CODE_UNSPECIFIED",
            "PROVISIONING_ERROR_CODE_IDEMPOTENCY_CONFLICT",
            "PROVISIONING_ERROR_CODE_RESOURCE_NAME_TAKEN",
            "PROVISIONING_ERROR_CODE_OPERATION_IN_PROGRESS",
            "PROVISIONING_ERROR_CODE_OUTCOME_UNKNOWN",
            "PROVISIONING_ERROR_CODE_SOURCE_NOT_PUBLIC",
            "PROVISIONING_ERROR_CODE_IMPORT_REF_INVALID",
            "PROVISIONING_ERROR_CODE_INVALID_CONTEXT",
            "PROVISIONING_ERROR_CODE_DELEGATION_DENIED",
            "PROVISIONING_ERROR_CODE_RESOURCE_CHANGED",
            "PROVISIONING_ERROR_CODE_RESOURCE_IN_USE",
            "PROVISIONING_ERROR_CODE_PLAN_EXPIRED",
            "PROVISIONING_ERROR_CODE_PLAN_CONSUMED",
            "PROVISIONING_ERROR_CODE_CONFIRMATION_REQUIRED",
            "PROVISIONING_ERROR_CODE_AUDIENCE_UNSUPPORTED",
            "PROVISIONING_ERROR_CODE_HEAD_CHANGED",
            "PROVISIONING_ERROR_CODE_POLICY_REVISION_STALE",
            "PROVISIONING_ERROR_CODE_MERGE_POLICY_DENIED",
            "PROVISIONING_ERROR_CODE_CONSENT_MISSING",
            "PROVISIONING_ERROR_CODE_UNAVAILABLE",
            "PROVISIONING_ERROR_CODE_LIMIT_EXCEEDED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisioningErrorCode;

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
                    "PROVISIONING_ERROR_CODE_UNSPECIFIED" => Ok(ProvisioningErrorCode::Unspecified),
                    "PROVISIONING_ERROR_CODE_IDEMPOTENCY_CONFLICT" => Ok(ProvisioningErrorCode::IdempotencyConflict),
                    "PROVISIONING_ERROR_CODE_RESOURCE_NAME_TAKEN" => Ok(ProvisioningErrorCode::ResourceNameTaken),
                    "PROVISIONING_ERROR_CODE_OPERATION_IN_PROGRESS" => Ok(ProvisioningErrorCode::OperationInProgress),
                    "PROVISIONING_ERROR_CODE_OUTCOME_UNKNOWN" => Ok(ProvisioningErrorCode::OutcomeUnknown),
                    "PROVISIONING_ERROR_CODE_SOURCE_NOT_PUBLIC" => Ok(ProvisioningErrorCode::SourceNotPublic),
                    "PROVISIONING_ERROR_CODE_IMPORT_REF_INVALID" => Ok(ProvisioningErrorCode::ImportRefInvalid),
                    "PROVISIONING_ERROR_CODE_INVALID_CONTEXT" => Ok(ProvisioningErrorCode::InvalidContext),
                    "PROVISIONING_ERROR_CODE_DELEGATION_DENIED" => Ok(ProvisioningErrorCode::DelegationDenied),
                    "PROVISIONING_ERROR_CODE_RESOURCE_CHANGED" => Ok(ProvisioningErrorCode::ResourceChanged),
                    "PROVISIONING_ERROR_CODE_RESOURCE_IN_USE" => Ok(ProvisioningErrorCode::ResourceInUse),
                    "PROVISIONING_ERROR_CODE_PLAN_EXPIRED" => Ok(ProvisioningErrorCode::PlanExpired),
                    "PROVISIONING_ERROR_CODE_PLAN_CONSUMED" => Ok(ProvisioningErrorCode::PlanConsumed),
                    "PROVISIONING_ERROR_CODE_CONFIRMATION_REQUIRED" => Ok(ProvisioningErrorCode::ConfirmationRequired),
                    "PROVISIONING_ERROR_CODE_AUDIENCE_UNSUPPORTED" => Ok(ProvisioningErrorCode::AudienceUnsupported),
                    "PROVISIONING_ERROR_CODE_HEAD_CHANGED" => Ok(ProvisioningErrorCode::HeadChanged),
                    "PROVISIONING_ERROR_CODE_POLICY_REVISION_STALE" => Ok(ProvisioningErrorCode::PolicyRevisionStale),
                    "PROVISIONING_ERROR_CODE_MERGE_POLICY_DENIED" => Ok(ProvisioningErrorCode::MergePolicyDenied),
                    "PROVISIONING_ERROR_CODE_CONSENT_MISSING" => Ok(ProvisioningErrorCode::ConsentMissing),
                    "PROVISIONING_ERROR_CODE_UNAVAILABLE" => Ok(ProvisioningErrorCode::Unavailable),
                    "PROVISIONING_ERROR_CODE_LIMIT_EXCEEDED" => Ok(ProvisioningErrorCode::LimitExceeded),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisioningRunState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "PROVISIONING_RUN_STATE_UNSPECIFIED",
            Self::Pending => "PROVISIONING_RUN_STATE_PENDING",
            Self::Running => "PROVISIONING_RUN_STATE_RUNNING",
            Self::WaitingForUser => "PROVISIONING_RUN_STATE_WAITING_FOR_USER",
            Self::Partial => "PROVISIONING_RUN_STATE_PARTIAL",
            Self::CancelRequested => "PROVISIONING_RUN_STATE_CANCEL_REQUESTED",
            Self::Succeeded => "PROVISIONING_RUN_STATE_SUCCEEDED",
            Self::Failed => "PROVISIONING_RUN_STATE_FAILED",
            Self::Cancelled => "PROVISIONING_RUN_STATE_CANCELLED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ProvisioningRunState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "PROVISIONING_RUN_STATE_UNSPECIFIED",
            "PROVISIONING_RUN_STATE_PENDING",
            "PROVISIONING_RUN_STATE_RUNNING",
            "PROVISIONING_RUN_STATE_WAITING_FOR_USER",
            "PROVISIONING_RUN_STATE_PARTIAL",
            "PROVISIONING_RUN_STATE_CANCEL_REQUESTED",
            "PROVISIONING_RUN_STATE_SUCCEEDED",
            "PROVISIONING_RUN_STATE_FAILED",
            "PROVISIONING_RUN_STATE_CANCELLED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisioningRunState;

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
                    "PROVISIONING_RUN_STATE_UNSPECIFIED" => Ok(ProvisioningRunState::Unspecified),
                    "PROVISIONING_RUN_STATE_PENDING" => Ok(ProvisioningRunState::Pending),
                    "PROVISIONING_RUN_STATE_RUNNING" => Ok(ProvisioningRunState::Running),
                    "PROVISIONING_RUN_STATE_WAITING_FOR_USER" => Ok(ProvisioningRunState::WaitingForUser),
                    "PROVISIONING_RUN_STATE_PARTIAL" => Ok(ProvisioningRunState::Partial),
                    "PROVISIONING_RUN_STATE_CANCEL_REQUESTED" => Ok(ProvisioningRunState::CancelRequested),
                    "PROVISIONING_RUN_STATE_SUCCEEDED" => Ok(ProvisioningRunState::Succeeded),
                    "PROVISIONING_RUN_STATE_FAILED" => Ok(ProvisioningRunState::Failed),
                    "PROVISIONING_RUN_STATE_CANCELLED" => Ok(ProvisioningRunState::Cancelled),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ProvisioningStepState {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "PROVISIONING_STEP_STATE_UNSPECIFIED",
            Self::Pending => "PROVISIONING_STEP_STATE_PENDING",
            Self::Running => "PROVISIONING_STEP_STATE_RUNNING",
            Self::Succeeded => "PROVISIONING_STEP_STATE_SUCCEEDED",
            Self::FailedRetryable => "PROVISIONING_STEP_STATE_FAILED_RETRYABLE",
            Self::FailedPermanent => "PROVISIONING_STEP_STATE_FAILED_PERMANENT",
            Self::UnknownOutcome => "PROVISIONING_STEP_STATE_UNKNOWN_OUTCOME",
            Self::Cancelled => "PROVISIONING_STEP_STATE_CANCELLED",
            Self::WaitingForUser => "PROVISIONING_STEP_STATE_WAITING_FOR_USER",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ProvisioningStepState {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "PROVISIONING_STEP_STATE_UNSPECIFIED",
            "PROVISIONING_STEP_STATE_PENDING",
            "PROVISIONING_STEP_STATE_RUNNING",
            "PROVISIONING_STEP_STATE_SUCCEEDED",
            "PROVISIONING_STEP_STATE_FAILED_RETRYABLE",
            "PROVISIONING_STEP_STATE_FAILED_PERMANENT",
            "PROVISIONING_STEP_STATE_UNKNOWN_OUTCOME",
            "PROVISIONING_STEP_STATE_CANCELLED",
            "PROVISIONING_STEP_STATE_WAITING_FOR_USER",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ProvisioningStepState;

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
                    "PROVISIONING_STEP_STATE_UNSPECIFIED" => Ok(ProvisioningStepState::Unspecified),
                    "PROVISIONING_STEP_STATE_PENDING" => Ok(ProvisioningStepState::Pending),
                    "PROVISIONING_STEP_STATE_RUNNING" => Ok(ProvisioningStepState::Running),
                    "PROVISIONING_STEP_STATE_SUCCEEDED" => Ok(ProvisioningStepState::Succeeded),
                    "PROVISIONING_STEP_STATE_FAILED_RETRYABLE" => Ok(ProvisioningStepState::FailedRetryable),
                    "PROVISIONING_STEP_STATE_FAILED_PERMANENT" => Ok(ProvisioningStepState::FailedPermanent),
                    "PROVISIONING_STEP_STATE_UNKNOWN_OUTCOME" => Ok(ProvisioningStepState::UnknownOutcome),
                    "PROVISIONING_STEP_STATE_CANCELLED" => Ok(ProvisioningStepState::Cancelled),
                    "PROVISIONING_STEP_STATE_WAITING_FOR_USER" => Ok(ProvisioningStepState::WaitingForUser),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for RepoRef {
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
        if !self.upstream.is_empty() {
            len += 1;
        }
        if !self.default_branch.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.RepoRef", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.upstream.is_empty() {
            struct_ser.serialize_field("upstream", &self.upstream)?;
        }
        if !self.default_branch.is_empty() {
            struct_ser.serialize_field("default_branch", &self.default_branch)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RepoRef {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "upstream",
            "default_branch",
            "defaultBranch",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Upstream,
            DefaultBranch,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "upstream" => Ok(GeneratedField::Upstream),
                            "defaultBranch" | "default_branch" => Ok(GeneratedField::DefaultBranch),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RepoRef;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.RepoRef")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RepoRef, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut upstream__ = None;
                let mut default_branch__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Upstream => {
                            if upstream__.is_some() {
                                return Err(serde::de::Error::duplicate_field("upstream"));
                            }
                            upstream__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DefaultBranch => {
                            if default_branch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("defaultBranch"));
                            }
                            default_branch__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RepoRef {
                    name: name__.unwrap_or_default(),
                    upstream: upstream__.unwrap_or_default(),
                    default_branch: default_branch__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.RepoRef", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ResolveRefsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.ids.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.ResolveRefsRequest", len)?;
        if !self.ids.is_empty() {
            struct_ser.serialize_field("ids", &self.ids)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ResolveRefsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "ids",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Ids,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "ids" => Ok(GeneratedField::Ids),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ResolveRefsRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.ResolveRefsRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ResolveRefsRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut ids__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Ids => {
                            if ids__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ids"));
                            }
                            ids__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ResolveRefsRequest {
                    ids: ids__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.ResolveRefsRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ResolveRefsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.refs.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.ResolveRefsResponse", len)?;
        if !self.refs.is_empty() {
            struct_ser.serialize_field("refs", &self.refs)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ResolveRefsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "refs",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Refs,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "refs" => Ok(GeneratedField::Refs),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ResolveRefsResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.ResolveRefsResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ResolveRefsResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut refs__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Refs => {
                            if refs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("refs"));
                            }
                            refs__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ResolveRefsResponse {
                    refs: refs__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.ResolveRefsResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RetainedResource {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.service.is_empty() {
            len += 1;
        }
        if !self.kind.is_empty() {
            len += 1;
        }
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.url.is_empty() {
            len += 1;
        }
        if self.reason != 0 {
            len += 1;
        }
        if !self.detail.is_empty() {
            len += 1;
        }
        if self.create_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.RetainedResource", len)?;
        if !self.service.is_empty() {
            struct_ser.serialize_field("service", &self.service)?;
        }
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.url.is_empty() {
            struct_ser.serialize_field("url", &self.url)?;
        }
        if self.reason != 0 {
            let v = RetentionReason::try_from(self.reason)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.reason)))?;
            struct_ser.serialize_field("reason", &v)?;
        }
        if !self.detail.is_empty() {
            struct_ser.serialize_field("detail", &self.detail)?;
        }
        if self.create_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("create_revision", ToString::to_string(&self.create_revision).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RetainedResource {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "service",
            "kind",
            "id",
            "name",
            "url",
            "reason",
            "detail",
            "create_revision",
            "createRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Service,
            Kind,
            Id,
            Name,
            Url,
            Reason,
            Detail,
            CreateRevision,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "service" => Ok(GeneratedField::Service),
                            "kind" => Ok(GeneratedField::Kind),
                            "id" => Ok(GeneratedField::Id),
                            "name" => Ok(GeneratedField::Name),
                            "url" => Ok(GeneratedField::Url),
                            "reason" => Ok(GeneratedField::Reason),
                            "detail" => Ok(GeneratedField::Detail),
                            "createRevision" | "create_revision" => Ok(GeneratedField::CreateRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RetainedResource;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.RetainedResource")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RetainedResource, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut service__ = None;
                let mut kind__ = None;
                let mut id__ = None;
                let mut name__ = None;
                let mut url__ = None;
                let mut reason__ = None;
                let mut detail__ = None;
                let mut create_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Service => {
                            if service__.is_some() {
                                return Err(serde::de::Error::duplicate_field("service"));
                            }
                            service__ = Some(map_.next_value()?);
                        }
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
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Url => {
                            if url__.is_some() {
                                return Err(serde::de::Error::duplicate_field("url"));
                            }
                            url__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Reason => {
                            if reason__.is_some() {
                                return Err(serde::de::Error::duplicate_field("reason"));
                            }
                            reason__ = Some(map_.next_value::<RetentionReason>()? as i32);
                        }
                        GeneratedField::Detail => {
                            if detail__.is_some() {
                                return Err(serde::de::Error::duplicate_field("detail"));
                            }
                            detail__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CreateRevision => {
                            if create_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("createRevision"));
                            }
                            create_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RetainedResource {
                    service: service__.unwrap_or_default(),
                    kind: kind__.unwrap_or_default(),
                    id: id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    url: url__.unwrap_or_default(),
                    reason: reason__.unwrap_or_default(),
                    detail: detail__.unwrap_or_default(),
                    create_revision: create_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.RetainedResource", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for RetentionReason {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "RETENTION_REASON_UNSPECIFIED",
            Self::Changed => "RETENTION_REASON_CHANGED",
            Self::InUse => "RETENTION_REASON_IN_USE",
            Self::CleanupUnsupported => "RETENTION_REASON_CLEANUP_UNSUPPORTED",
            Self::NeverRemoved => "RETENTION_REASON_NEVER_REMOVED",
            Self::OutcomeUnknown => "RETENTION_REASON_OUTCOME_UNKNOWN",
            Self::RevocationUnconfirmed => "RETENTION_REASON_REVOCATION_UNCONFIRMED",
            Self::NotAuthorized => "RETENTION_REASON_NOT_AUTHORIZED",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for RetentionReason {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "RETENTION_REASON_UNSPECIFIED",
            "RETENTION_REASON_CHANGED",
            "RETENTION_REASON_IN_USE",
            "RETENTION_REASON_CLEANUP_UNSUPPORTED",
            "RETENTION_REASON_NEVER_REMOVED",
            "RETENTION_REASON_OUTCOME_UNKNOWN",
            "RETENTION_REASON_REVOCATION_UNCONFIRMED",
            "RETENTION_REASON_NOT_AUTHORIZED",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RetentionReason;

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
                    "RETENTION_REASON_UNSPECIFIED" => Ok(RetentionReason::Unspecified),
                    "RETENTION_REASON_CHANGED" => Ok(RetentionReason::Changed),
                    "RETENTION_REASON_IN_USE" => Ok(RetentionReason::InUse),
                    "RETENTION_REASON_CLEANUP_UNSUPPORTED" => Ok(RetentionReason::CleanupUnsupported),
                    "RETENTION_REASON_NEVER_REMOVED" => Ok(RetentionReason::NeverRemoved),
                    "RETENTION_REASON_OUTCOME_UNKNOWN" => Ok(RetentionReason::OutcomeUnknown),
                    "RETENTION_REASON_REVOCATION_UNCONFIRMED" => Ok(RetentionReason::RevocationUnconfirmed),
                    "RETENTION_REASON_NOT_AUTHORIZED" => Ok(RetentionReason::NotAuthorized),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for RunnerIncarnation {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.incarnation_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.RunnerIncarnation", len)?;
        if !self.incarnation_id.is_empty() {
            struct_ser.serialize_field("incarnation_id", &self.incarnation_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for RunnerIncarnation {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "incarnation_id",
            "incarnationId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IncarnationId,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "incarnationId" | "incarnation_id" => Ok(GeneratedField::IncarnationId),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = RunnerIncarnation;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.RunnerIncarnation")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<RunnerIncarnation, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut incarnation_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IncarnationId => {
                            if incarnation_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("incarnationId"));
                            }
                            incarnation_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(RunnerIncarnation {
                    incarnation_id: incarnation_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.RunnerIncarnation", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ServiceManifest {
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
        if !self.label.is_empty() {
            len += 1;
        }
        if !self.route.is_empty() {
            len += 1;
        }
        if self.setup_mode {
            len += 1;
        }
        if self.admin_only {
            len += 1;
        }
        if !self.display.is_empty() {
            len += 1;
        }
        if !self.ws_paths.is_empty() {
            len += 1;
        }
        if self.notification_path.is_some() {
            len += 1;
        }
        if self.version.is_some() {
            len += 1;
        }
        if self.ui_hash.is_some() {
            len += 1;
        }
        if self.status.is_some() {
            len += 1;
        }
        if self.metadata.is_some() {
            len += 1;
        }
        if self.commands_path.is_some() {
            len += 1;
        }
        if !self.notification_sounds.is_empty() {
            len += 1;
        }
        if !self.capabilities.is_empty() {
            len += 1;
        }
        if !self.capability_base_paths.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.ServiceManifest", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.label.is_empty() {
            struct_ser.serialize_field("label", &self.label)?;
        }
        if !self.route.is_empty() {
            struct_ser.serialize_field("route", &self.route)?;
        }
        if self.setup_mode {
            struct_ser.serialize_field("setup_mode", &self.setup_mode)?;
        }
        if self.admin_only {
            struct_ser.serialize_field("admin_only", &self.admin_only)?;
        }
        if !self.display.is_empty() {
            struct_ser.serialize_field("display", &self.display)?;
        }
        if !self.ws_paths.is_empty() {
            struct_ser.serialize_field("ws_paths", &self.ws_paths)?;
        }
        if let Some(v) = self.notification_path.as_ref() {
            struct_ser.serialize_field("notification_path", v)?;
        }
        if let Some(v) = self.version.as_ref() {
            struct_ser.serialize_field("version", v)?;
        }
        if let Some(v) = self.ui_hash.as_ref() {
            struct_ser.serialize_field("ui_hash", v)?;
        }
        if let Some(v) = self.status.as_ref() {
            struct_ser.serialize_field("status", v)?;
        }
        if let Some(v) = self.metadata.as_ref() {
            struct_ser.serialize_field("metadata", v)?;
        }
        if let Some(v) = self.commands_path.as_ref() {
            struct_ser.serialize_field("commands_path", v)?;
        }
        if !self.notification_sounds.is_empty() {
            struct_ser.serialize_field("notification_sounds", &self.notification_sounds)?;
        }
        if !self.capabilities.is_empty() {
            struct_ser.serialize_field("capabilities", &self.capabilities)?;
        }
        if !self.capability_base_paths.is_empty() {
            struct_ser.serialize_field("capability_base_paths", &self.capability_base_paths)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ServiceManifest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "label",
            "route",
            "setup_mode",
            "setupMode",
            "admin_only",
            "adminOnly",
            "display",
            "ws_paths",
            "wsPaths",
            "notification_path",
            "notificationPath",
            "version",
            "ui_hash",
            "uiHash",
            "status",
            "metadata",
            "commands_path",
            "commandsPath",
            "notification_sounds",
            "notificationSounds",
            "capabilities",
            "capability_base_paths",
            "capabilityBasePaths",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Label,
            Route,
            SetupMode,
            AdminOnly,
            Display,
            WsPaths,
            NotificationPath,
            Version,
            UiHash,
            Status,
            Metadata,
            CommandsPath,
            NotificationSounds,
            Capabilities,
            CapabilityBasePaths,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "label" => Ok(GeneratedField::Label),
                            "route" => Ok(GeneratedField::Route),
                            "setupMode" | "setup_mode" => Ok(GeneratedField::SetupMode),
                            "adminOnly" | "admin_only" => Ok(GeneratedField::AdminOnly),
                            "display" => Ok(GeneratedField::Display),
                            "wsPaths" | "ws_paths" => Ok(GeneratedField::WsPaths),
                            "notificationPath" | "notification_path" => Ok(GeneratedField::NotificationPath),
                            "version" => Ok(GeneratedField::Version),
                            "uiHash" | "ui_hash" => Ok(GeneratedField::UiHash),
                            "status" => Ok(GeneratedField::Status),
                            "metadata" => Ok(GeneratedField::Metadata),
                            "commandsPath" | "commands_path" => Ok(GeneratedField::CommandsPath),
                            "notificationSounds" | "notification_sounds" => Ok(GeneratedField::NotificationSounds),
                            "capabilities" => Ok(GeneratedField::Capabilities),
                            "capabilityBasePaths" | "capability_base_paths" => Ok(GeneratedField::CapabilityBasePaths),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ServiceManifest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.ServiceManifest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ServiceManifest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut label__ = None;
                let mut route__ = None;
                let mut setup_mode__ = None;
                let mut admin_only__ = None;
                let mut display__ = None;
                let mut ws_paths__ = None;
                let mut notification_path__ = None;
                let mut version__ = None;
                let mut ui_hash__ = None;
                let mut status__ = None;
                let mut metadata__ = None;
                let mut commands_path__ = None;
                let mut notification_sounds__ = None;
                let mut capabilities__ = None;
                let mut capability_base_paths__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Label => {
                            if label__.is_some() {
                                return Err(serde::de::Error::duplicate_field("label"));
                            }
                            label__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Route => {
                            if route__.is_some() {
                                return Err(serde::de::Error::duplicate_field("route"));
                            }
                            route__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SetupMode => {
                            if setup_mode__.is_some() {
                                return Err(serde::de::Error::duplicate_field("setupMode"));
                            }
                            setup_mode__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AdminOnly => {
                            if admin_only__.is_some() {
                                return Err(serde::de::Error::duplicate_field("adminOnly"));
                            }
                            admin_only__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Display => {
                            if display__.is_some() {
                                return Err(serde::de::Error::duplicate_field("display"));
                            }
                            display__ = Some(map_.next_value()?);
                        }
                        GeneratedField::WsPaths => {
                            if ws_paths__.is_some() {
                                return Err(serde::de::Error::duplicate_field("wsPaths"));
                            }
                            ws_paths__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NotificationPath => {
                            if notification_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("notificationPath"));
                            }
                            notification_path__ = map_.next_value()?;
                        }
                        GeneratedField::Version => {
                            if version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("version"));
                            }
                            version__ = map_.next_value()?;
                        }
                        GeneratedField::UiHash => {
                            if ui_hash__.is_some() {
                                return Err(serde::de::Error::duplicate_field("uiHash"));
                            }
                            ui_hash__ = map_.next_value()?;
                        }
                        GeneratedField::Status => {
                            if status__.is_some() {
                                return Err(serde::de::Error::duplicate_field("status"));
                            }
                            status__ = map_.next_value()?;
                        }
                        GeneratedField::Metadata => {
                            if metadata__.is_some() {
                                return Err(serde::de::Error::duplicate_field("metadata"));
                            }
                            metadata__ = map_.next_value()?;
                        }
                        GeneratedField::CommandsPath => {
                            if commands_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commandsPath"));
                            }
                            commands_path__ = map_.next_value()?;
                        }
                        GeneratedField::NotificationSounds => {
                            if notification_sounds__.is_some() {
                                return Err(serde::de::Error::duplicate_field("notificationSounds"));
                            }
                            notification_sounds__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::Capabilities => {
                            if capabilities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("capabilities"));
                            }
                            capabilities__ = Some(map_.next_value()?);
                        }
                        GeneratedField::CapabilityBasePaths => {
                            if capability_base_paths__.is_some() {
                                return Err(serde::de::Error::duplicate_field("capabilityBasePaths"));
                            }
                            capability_base_paths__ = Some(
                                map_.next_value::<std::collections::HashMap<_, _>>()?
                            );
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ServiceManifest {
                    name: name__.unwrap_or_default(),
                    label: label__.unwrap_or_default(),
                    route: route__.unwrap_or_default(),
                    setup_mode: setup_mode__.unwrap_or_default(),
                    admin_only: admin_only__.unwrap_or_default(),
                    display: display__.unwrap_or_default(),
                    ws_paths: ws_paths__.unwrap_or_default(),
                    notification_path: notification_path__,
                    version: version__,
                    ui_hash: ui_hash__,
                    status: status__,
                    metadata: metadata__,
                    commands_path: commands_path__,
                    notification_sounds: notification_sounds__.unwrap_or_default(),
                    capabilities: capabilities__.unwrap_or_default(),
                    capability_base_paths: capability_base_paths__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.ServiceManifest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SlashCommand {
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
        if !self.aliases.is_empty() {
            len += 1;
        }
        if !self.description.is_empty() {
            len += 1;
        }
        if !self.usage.is_empty() {
            len += 1;
        }
        if !self.arg_placeholder.is_empty() {
            len += 1;
        }
        if self.requires_arg {
            len += 1;
        }
        if self.shareable.is_some() {
            len += 1;
        }
        if self.action.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.SlashCommand", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.aliases.is_empty() {
            struct_ser.serialize_field("aliases", &self.aliases)?;
        }
        if !self.description.is_empty() {
            struct_ser.serialize_field("description", &self.description)?;
        }
        if !self.usage.is_empty() {
            struct_ser.serialize_field("usage", &self.usage)?;
        }
        if !self.arg_placeholder.is_empty() {
            struct_ser.serialize_field("arg_placeholder", &self.arg_placeholder)?;
        }
        if self.requires_arg {
            struct_ser.serialize_field("requires_arg", &self.requires_arg)?;
        }
        if let Some(v) = self.shareable.as_ref() {
            struct_ser.serialize_field("shareable", v)?;
        }
        if let Some(v) = self.action.as_ref() {
            struct_ser.serialize_field("action", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SlashCommand {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "aliases",
            "description",
            "usage",
            "arg_placeholder",
            "argPlaceholder",
            "requires_arg",
            "requiresArg",
            "shareable",
            "action",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Aliases,
            Description,
            Usage,
            ArgPlaceholder,
            RequiresArg,
            Shareable,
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
                            "name" => Ok(GeneratedField::Name),
                            "aliases" => Ok(GeneratedField::Aliases),
                            "description" => Ok(GeneratedField::Description),
                            "usage" => Ok(GeneratedField::Usage),
                            "argPlaceholder" | "arg_placeholder" => Ok(GeneratedField::ArgPlaceholder),
                            "requiresArg" | "requires_arg" => Ok(GeneratedField::RequiresArg),
                            "shareable" => Ok(GeneratedField::Shareable),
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
            type Value = SlashCommand;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.SlashCommand")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SlashCommand, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut aliases__ = None;
                let mut description__ = None;
                let mut usage__ = None;
                let mut arg_placeholder__ = None;
                let mut requires_arg__ = None;
                let mut shareable__ = None;
                let mut action__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Aliases => {
                            if aliases__.is_some() {
                                return Err(serde::de::Error::duplicate_field("aliases"));
                            }
                            aliases__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Description => {
                            if description__.is_some() {
                                return Err(serde::de::Error::duplicate_field("description"));
                            }
                            description__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Usage => {
                            if usage__.is_some() {
                                return Err(serde::de::Error::duplicate_field("usage"));
                            }
                            usage__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ArgPlaceholder => {
                            if arg_placeholder__.is_some() {
                                return Err(serde::de::Error::duplicate_field("argPlaceholder"));
                            }
                            arg_placeholder__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RequiresArg => {
                            if requires_arg__.is_some() {
                                return Err(serde::de::Error::duplicate_field("requiresArg"));
                            }
                            requires_arg__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Shareable => {
                            if shareable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shareable"));
                            }
                            shareable__ = map_.next_value()?;
                        }
                        GeneratedField::Action => {
                            if action__.is_some() {
                                return Err(serde::de::Error::duplicate_field("action"));
                            }
                            action__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SlashCommand {
                    name: name__.unwrap_or_default(),
                    aliases: aliases__.unwrap_or_default(),
                    description: description__.unwrap_or_default(),
                    usage: usage__.unwrap_or_default(),
                    arg_placeholder: arg_placeholder__.unwrap_or_default(),
                    requires_arg: requires_arg__.unwrap_or_default(),
                    shareable: shareable__,
                    action: action__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.SlashCommand", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SlashCommandAction {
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
        if !self.endpoint.is_empty() {
            len += 1;
        }
        if !self.body.is_empty() {
            len += 1;
        }
        if !self.title.is_empty() {
            len += 1;
        }
        if !self.route.is_empty() {
            len += 1;
        }
        if !self.empty_route.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.SlashCommandAction", len)?;
        if !self.kind.is_empty() {
            struct_ser.serialize_field("kind", &self.kind)?;
        }
        if !self.endpoint.is_empty() {
            struct_ser.serialize_field("endpoint", &self.endpoint)?;
        }
        if !self.body.is_empty() {
            struct_ser.serialize_field("body", &self.body)?;
        }
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if !self.route.is_empty() {
            struct_ser.serialize_field("route", &self.route)?;
        }
        if !self.empty_route.is_empty() {
            struct_ser.serialize_field("empty_route", &self.empty_route)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SlashCommandAction {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "kind",
            "endpoint",
            "body",
            "title",
            "route",
            "empty_route",
            "emptyRoute",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Kind,
            Endpoint,
            Body,
            Title,
            Route,
            EmptyRoute,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "endpoint" => Ok(GeneratedField::Endpoint),
                            "body" => Ok(GeneratedField::Body),
                            "title" => Ok(GeneratedField::Title),
                            "route" => Ok(GeneratedField::Route),
                            "emptyRoute" | "empty_route" => Ok(GeneratedField::EmptyRoute),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SlashCommandAction;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.SlashCommandAction")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SlashCommandAction, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut kind__ = None;
                let mut endpoint__ = None;
                let mut body__ = None;
                let mut title__ = None;
                let mut route__ = None;
                let mut empty_route__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Kind => {
                            if kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("kind"));
                            }
                            kind__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Endpoint => {
                            if endpoint__.is_some() {
                                return Err(serde::de::Error::duplicate_field("endpoint"));
                            }
                            endpoint__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Body => {
                            if body__.is_some() {
                                return Err(serde::de::Error::duplicate_field("body"));
                            }
                            body__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Title => {
                            if title__.is_some() {
                                return Err(serde::de::Error::duplicate_field("title"));
                            }
                            title__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Route => {
                            if route__.is_some() {
                                return Err(serde::de::Error::duplicate_field("route"));
                            }
                            route__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EmptyRoute => {
                            if empty_route__.is_some() {
                                return Err(serde::de::Error::duplicate_field("emptyRoute"));
                            }
                            empty_route__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SlashCommandAction {
                    kind: kind__.unwrap_or_default(),
                    endpoint: endpoint__.unwrap_or_default(),
                    body: body__.unwrap_or_default(),
                    title: title__.unwrap_or_default(),
                    route: route__.unwrap_or_default(),
                    empty_route: empty_route__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.SlashCommandAction", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SlashCommandAnswer {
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
        if self.body.is_some() {
            len += 1;
        }
        if self.shareable.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.SlashCommandAnswer", len)?;
        if !self.title.is_empty() {
            struct_ser.serialize_field("title", &self.title)?;
        }
        if let Some(v) = self.body.as_ref() {
            struct_ser.serialize_field("body", v)?;
        }
        if let Some(v) = self.shareable.as_ref() {
            struct_ser.serialize_field("shareable", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SlashCommandAnswer {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "title",
            "body",
            "shareable",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Title,
            Body,
            Shareable,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "shareable" => Ok(GeneratedField::Shareable),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SlashCommandAnswer;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.SlashCommandAnswer")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SlashCommandAnswer, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut title__ = None;
                let mut body__ = None;
                let mut shareable__ = None;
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
                            body__ = map_.next_value()?;
                        }
                        GeneratedField::Shareable => {
                            if shareable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("shareable"));
                            }
                            shareable__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SlashCommandAnswer {
                    title: title__.unwrap_or_default(),
                    body: body__,
                    shareable: shareable__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.SlashCommandAnswer", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SlashCommandManifest {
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
        if !self.commands.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.SlashCommandManifest", len)?;
        if self.version != 0 {
            struct_ser.serialize_field("version", &self.version)?;
        }
        if !self.commands.is_empty() {
            struct_ser.serialize_field("commands", &self.commands)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SlashCommandManifest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "version",
            "commands",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Version,
            Commands,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "commands" => Ok(GeneratedField::Commands),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SlashCommandManifest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.SlashCommandManifest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SlashCommandManifest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut version__ = None;
                let mut commands__ = None;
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
                        GeneratedField::Commands => {
                            if commands__.is_some() {
                                return Err(serde::de::Error::duplicate_field("commands"));
                            }
                            commands__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SlashCommandManifest {
                    version: version__.unwrap_or_default(),
                    commands: commands__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.SlashCommandManifest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SmallCountBucket {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "SMALL_COUNT_BUCKET_UNSPECIFIED",
            Self::Zero => "SMALL_COUNT_BUCKET_ZERO",
            Self::OneToFive => "SMALL_COUNT_BUCKET_ONE_TO_FIVE",
            Self::SixToTwenty => "SMALL_COUNT_BUCKET_SIX_TO_TWENTY",
            Self::TwentyOnePlus => "SMALL_COUNT_BUCKET_TWENTY_ONE_PLUS",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for SmallCountBucket {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "SMALL_COUNT_BUCKET_UNSPECIFIED",
            "SMALL_COUNT_BUCKET_ZERO",
            "SMALL_COUNT_BUCKET_ONE_TO_FIVE",
            "SMALL_COUNT_BUCKET_SIX_TO_TWENTY",
            "SMALL_COUNT_BUCKET_TWENTY_ONE_PLUS",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SmallCountBucket;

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
                    "SMALL_COUNT_BUCKET_UNSPECIFIED" => Ok(SmallCountBucket::Unspecified),
                    "SMALL_COUNT_BUCKET_ZERO" => Ok(SmallCountBucket::Zero),
                    "SMALL_COUNT_BUCKET_ONE_TO_FIVE" => Ok(SmallCountBucket::OneToFive),
                    "SMALL_COUNT_BUCKET_SIX_TO_TWENTY" => Ok(SmallCountBucket::SixToTwenty),
                    "SMALL_COUNT_BUCKET_TWENTY_ONE_PLUS" => Ok(SmallCountBucket::TwentyOnePlus),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for ThemePayload {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.theme.is_some() {
            len += 1;
        }
        if self.skin.is_some() {
            len += 1;
        }
        if self.knobs.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.ThemePayload", len)?;
        if let Some(v) = self.theme.as_ref() {
            struct_ser.serialize_field("theme", v)?;
        }
        if let Some(v) = self.skin.as_ref() {
            struct_ser.serialize_field("skin", v)?;
        }
        if let Some(v) = self.knobs.as_ref() {
            struct_ser.serialize_field("knobs", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ThemePayload {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "theme",
            "skin",
            "knobs",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Theme,
            Skin,
            Knobs,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "theme" => Ok(GeneratedField::Theme),
                            "skin" => Ok(GeneratedField::Skin),
                            "knobs" => Ok(GeneratedField::Knobs),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ThemePayload;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.ThemePayload")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ThemePayload, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut theme__ = None;
                let mut skin__ = None;
                let mut knobs__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Theme => {
                            if theme__.is_some() {
                                return Err(serde::de::Error::duplicate_field("theme"));
                            }
                            theme__ = map_.next_value()?;
                        }
                        GeneratedField::Skin => {
                            if skin__.is_some() {
                                return Err(serde::de::Error::duplicate_field("skin"));
                            }
                            skin__ = map_.next_value()?;
                        }
                        GeneratedField::Knobs => {
                            if knobs__.is_some() {
                                return Err(serde::de::Error::duplicate_field("knobs"));
                            }
                            knobs__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ThemePayload {
                    theme: theme__,
                    skin: skin__,
                    knobs: knobs__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.ThemePayload", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WebhookEnvelope {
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
        if self.timestamp.is_some() {
            len += 1;
        }
        if self.data.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.WebhookEnvelope", len)?;
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        if let Some(v) = self.data.as_ref() {
            struct_ser.serialize_field("data", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WebhookEnvelope {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "type",
            "timestamp",
            "data",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Type,
            Timestamp,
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
                            "type" => Ok(GeneratedField::Type),
                            "timestamp" => Ok(GeneratedField::Timestamp),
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
            type Value = WebhookEnvelope;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.WebhookEnvelope")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WebhookEnvelope, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut r#type__ = None;
                let mut timestamp__ = None;
                let mut data__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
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
                Ok(WebhookEnvelope {
                    r#type: r#type__.unwrap_or_default(),
                    timestamp: timestamp__,
                    data: data__,
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.WebhookEnvelope", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkerAttempt {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.spawn_attempt_id.is_empty() {
            len += 1;
        }
        if !self.vm_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.WorkerAttempt", len)?;
        if !self.spawn_attempt_id.is_empty() {
            struct_ser.serialize_field("spawn_attempt_id", &self.spawn_attempt_id)?;
        }
        if !self.vm_id.is_empty() {
            struct_ser.serialize_field("vm_id", &self.vm_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkerAttempt {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "spawn_attempt_id",
            "spawnAttemptId",
            "vm_id",
            "vmId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SpawnAttemptId,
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
                            "spawnAttemptId" | "spawn_attempt_id" => Ok(GeneratedField::SpawnAttemptId),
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
            type Value = WorkerAttempt;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.WorkerAttempt")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkerAttempt, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut spawn_attempt_id__ = None;
                let mut vm_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SpawnAttemptId => {
                            if spawn_attempt_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("spawnAttemptId"));
                            }
                            spawn_attempt_id__ = Some(map_.next_value()?);
                        }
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
                Ok(WorkerAttempt {
                    spawn_attempt_id: spawn_attempt_id__.unwrap_or_default(),
                    vm_id: vm_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.WorkerAttempt", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkflowActionContext {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.actor_issuer.is_empty() {
            len += 1;
        }
        if !self.actor_subject.is_empty() {
            len += 1;
        }
        if self.actor_kind != 0 {
            len += 1;
        }
        if !self.team_id.is_empty() {
            len += 1;
        }
        if !self.instance_id.is_empty() {
            len += 1;
        }
        if !self.work_item_id.is_empty() {
            len += 1;
        }
        if !self.action_id.is_empty() {
            len += 1;
        }
        if self.target.is_some() {
            len += 1;
        }
        if self.policy_revision != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.WorkflowActionContext", len)?;
        if !self.actor_issuer.is_empty() {
            struct_ser.serialize_field("actor_issuer", &self.actor_issuer)?;
        }
        if !self.actor_subject.is_empty() {
            struct_ser.serialize_field("actor_subject", &self.actor_subject)?;
        }
        if self.actor_kind != 0 {
            let v = ActingPrincipalKind::try_from(self.actor_kind)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.actor_kind)))?;
            struct_ser.serialize_field("actor_kind", &v)?;
        }
        if !self.team_id.is_empty() {
            struct_ser.serialize_field("team_id", &self.team_id)?;
        }
        if !self.instance_id.is_empty() {
            struct_ser.serialize_field("instance_id", &self.instance_id)?;
        }
        if !self.work_item_id.is_empty() {
            struct_ser.serialize_field("work_item_id", &self.work_item_id)?;
        }
        if !self.action_id.is_empty() {
            struct_ser.serialize_field("action_id", &self.action_id)?;
        }
        if let Some(v) = self.target.as_ref() {
            struct_ser.serialize_field("target", v)?;
        }
        if self.policy_revision != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("policy_revision", ToString::to_string(&self.policy_revision).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkflowActionContext {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "actor_issuer",
            "actorIssuer",
            "actor_subject",
            "actorSubject",
            "actor_kind",
            "actorKind",
            "team_id",
            "teamId",
            "instance_id",
            "instanceId",
            "work_item_id",
            "workItemId",
            "action_id",
            "actionId",
            "target",
            "policy_revision",
            "policyRevision",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ActorIssuer,
            ActorSubject,
            ActorKind,
            TeamId,
            InstanceId,
            WorkItemId,
            ActionId,
            Target,
            PolicyRevision,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "actorIssuer" | "actor_issuer" => Ok(GeneratedField::ActorIssuer),
                            "actorSubject" | "actor_subject" => Ok(GeneratedField::ActorSubject),
                            "actorKind" | "actor_kind" => Ok(GeneratedField::ActorKind),
                            "teamId" | "team_id" => Ok(GeneratedField::TeamId),
                            "instanceId" | "instance_id" => Ok(GeneratedField::InstanceId),
                            "workItemId" | "work_item_id" => Ok(GeneratedField::WorkItemId),
                            "actionId" | "action_id" => Ok(GeneratedField::ActionId),
                            "target" => Ok(GeneratedField::Target),
                            "policyRevision" | "policy_revision" => Ok(GeneratedField::PolicyRevision),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkflowActionContext;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.WorkflowActionContext")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkflowActionContext, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut actor_issuer__ = None;
                let mut actor_subject__ = None;
                let mut actor_kind__ = None;
                let mut team_id__ = None;
                let mut instance_id__ = None;
                let mut work_item_id__ = None;
                let mut action_id__ = None;
                let mut target__ = None;
                let mut policy_revision__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ActorIssuer => {
                            if actor_issuer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actorIssuer"));
                            }
                            actor_issuer__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ActorSubject => {
                            if actor_subject__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actorSubject"));
                            }
                            actor_subject__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ActorKind => {
                            if actor_kind__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actorKind"));
                            }
                            actor_kind__ = Some(map_.next_value::<ActingPrincipalKind>()? as i32);
                        }
                        GeneratedField::TeamId => {
                            if team_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("teamId"));
                            }
                            team_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InstanceId => {
                            if instance_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("instanceId"));
                            }
                            instance_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::WorkItemId => {
                            if work_item_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("workItemId"));
                            }
                            work_item_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ActionId => {
                            if action_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("actionId"));
                            }
                            action_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Target => {
                            if target__.is_some() {
                                return Err(serde::de::Error::duplicate_field("target"));
                            }
                            target__ = map_.next_value()?;
                        }
                        GeneratedField::PolicyRevision => {
                            if policy_revision__.is_some() {
                                return Err(serde::de::Error::duplicate_field("policyRevision"));
                            }
                            policy_revision__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkflowActionContext {
                    actor_issuer: actor_issuer__.unwrap_or_default(),
                    actor_subject: actor_subject__.unwrap_or_default(),
                    actor_kind: actor_kind__.unwrap_or_default(),
                    team_id: team_id__.unwrap_or_default(),
                    instance_id: instance_id__.unwrap_or_default(),
                    work_item_id: work_item_id__.unwrap_or_default(),
                    action_id: action_id__.unwrap_or_default(),
                    target: target__,
                    policy_revision: policy_revision__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.WorkflowActionContext", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for WorkflowActionTarget {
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
        if !self.repo_id.is_empty() {
            len += 1;
        }
        if self.pr_number.is_some() {
            len += 1;
        }
        if !self.base_ref.is_empty() {
            len += 1;
        }
        if !self.expected_head_sha.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("workfort.common.v1.WorkflowActionTarget", len)?;
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.repo_id.is_empty() {
            struct_ser.serialize_field("repo_id", &self.repo_id)?;
        }
        if let Some(v) = self.pr_number.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("pr_number", ToString::to_string(&v).as_str())?;
        }
        if !self.base_ref.is_empty() {
            struct_ser.serialize_field("base_ref", &self.base_ref)?;
        }
        if !self.expected_head_sha.is_empty() {
            struct_ser.serialize_field("expected_head_sha", &self.expected_head_sha)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for WorkflowActionTarget {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "provider",
            "repo_id",
            "repoId",
            "pr_number",
            "prNumber",
            "base_ref",
            "baseRef",
            "expected_head_sha",
            "expectedHeadSha",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Provider,
            RepoId,
            PrNumber,
            BaseRef,
            ExpectedHeadSha,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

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
                            "repoId" | "repo_id" => Ok(GeneratedField::RepoId),
                            "prNumber" | "pr_number" => Ok(GeneratedField::PrNumber),
                            "baseRef" | "base_ref" => Ok(GeneratedField::BaseRef),
                            "expectedHeadSha" | "expected_head_sha" => Ok(GeneratedField::ExpectedHeadSha),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = WorkflowActionTarget;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct workfort.common.v1.WorkflowActionTarget")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<WorkflowActionTarget, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut provider__ = None;
                let mut repo_id__ = None;
                let mut pr_number__ = None;
                let mut base_ref__ = None;
                let mut expected_head_sha__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::RepoId => {
                            if repo_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("repoId"));
                            }
                            repo_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PrNumber => {
                            if pr_number__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prNumber"));
                            }
                            pr_number__ = 
                                map_.next_value::<::std::option::Option<::pbjson::private::NumberDeserialize<_>>>()?.map(|x| x.0)
                            ;
                        }
                        GeneratedField::BaseRef => {
                            if base_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("baseRef"));
                            }
                            base_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ExpectedHeadSha => {
                            if expected_head_sha__.is_some() {
                                return Err(serde::de::Error::duplicate_field("expectedHeadSha"));
                            }
                            expected_head_sha__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(WorkflowActionTarget {
                    provider: provider__.unwrap_or_default(),
                    repo_id: repo_id__.unwrap_or_default(),
                    pr_number: pr_number__,
                    base_ref: base_ref__.unwrap_or_default(),
                    expected_head_sha: expected_head_sha__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("workfort.common.v1.WorkflowActionTarget", FIELDS, GeneratedVisitor)
    }
}
