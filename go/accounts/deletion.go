package accounts

// AccountDeleted records a user who deleted their own account from the
// profile, which halogen.Panel.AccountDeletion offers. The deletion's
// transaction dispatches it before the user's row goes, so that a listener
// that laravel.ListenAtDispatch registers still finds the user, and the
// others run once the transaction commits.
type AccountDeleted struct{ Panel, Actor, IP string }
