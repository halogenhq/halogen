package admin

//#region panels/navigation/user-menu-2
import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// Languages offers the team English and Spanish.
func Languages() *halogen.Panel[models.User] {
	return Panel().Translations("es", []byte(`{"resources.created":"Creado."}`)).Locales("en", "es")
}

//#endregion panels/navigation/user-menu-2
