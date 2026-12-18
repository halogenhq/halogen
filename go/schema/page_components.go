package schema

// PageComponents returns every page that every renderer provides, in the
// contract's order, which a renderer's bundle holds an entry of each.
func PageComponents() []PageComponent {
	return []PageComponent{
		PageComponentAuthLogin,
		PageComponentAuthRequestPasswordReset,
		PageComponentAuthResetPassword,
		PageComponentAuthRegister,
		PageComponentAuthEmailVerificationPrompt,
		PageComponentAuthMultiFactorChallenge,
		PageComponentAuthSetUpRequiredMultiFactorAuthentication,
		PageComponentAuthConfirmPassword,
		PageComponentDashboard,
		PageComponentError,
		PageComponentPagesShow,
		PageComponentResourcesIndex,
		PageComponentResourcesCreate,
		PageComponentResourcesEdit,
		PageComponentResourcesView,
		PageComponentResourcesRelated,
		PageComponentActivityIndex,
		PageComponentOAuthAuthorize,
		PageComponentScreensIndex,
		PageComponentScreensShow,
	}
}
