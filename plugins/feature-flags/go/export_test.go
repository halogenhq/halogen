package featureflags

import "halogenhq.dev/halogen"

// FlagsOf returns the store of the plugin's flags.
func FlagsOf[U User](p *Plugin[U]) halogen.TableSource[Flag, U] { return flags[U]{p} }

// StoredValuesOf returns the store of the values of the plugin's flags.
func StoredValuesOf[U User](p *Plugin[U]) halogen.TableSource[StoredValue, U] {
	return storedValues[U]{p}
}
