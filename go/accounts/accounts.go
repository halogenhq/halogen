// Package accounts is what a host's code configures, implements and reads
// of a panel's accounts, as Filament's auth features: the second factors,
// the sign-up page, social login, impersonation, verified email changes,
// password confirmation, and the events and mails of each. A panel turns
// each on with its own setter, such as halogen.Panel.Registration or
// halogen.Panel.MultiFactorAuthentication. The package is named accounts
// so that it never meets Laravel for Go's auth in an import.
package accounts
