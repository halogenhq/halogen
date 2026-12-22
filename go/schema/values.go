package schema

// Colored is a value with a color, such as a constant of an enum type, which
// a builder's EnumColors reads.
type Colored interface {
	comparable
	Color() Color
}

// Iconed is a value with an icon, such as a constant of an enum type, which a
// builder's EnumIcons reads.
type Iconed interface {
	comparable
	Icon() Icon
}
