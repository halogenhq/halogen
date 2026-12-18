package admin

//#region integrations/assistant/conversation-model
import "halogenhq.dev/halogen/assistant"

// Conversations keeps the team's conversations with the panel's assistant
// in the halogen_conversations and halogen_conversation_messages tables,
// encrypted, and the tokens that their steps spent in
// halogen_conversation_tokens.
var Conversations = assistant.NewConversations("halogen_conversations")

//#endregion integrations/assistant/conversation-model
