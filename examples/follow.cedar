@id("alice-follow-discord-channel")
permit(
    principal == Dekopon::Principal::"alice",
    action in [Dekopon::Action::"dekopon-provider-follow.stay",
               Dekopon::Action::"dekopon-provider-follow.leave"],
    resource == Dekopon::Provider::"dekopon-provider-follow"
)
when {
    context.via == "dekopon-gatewayd"
    && context.agent == "assistant"
    && context has transport && context.transport == "discord"
    && context has transportKind && context.transportKind == "discord"
    && context has conversation
    && context.conversation.kind == "channel"
    && context.conversation has container
    && context.conversation.container == "100"
    && context.conversation.id == "200"
};
