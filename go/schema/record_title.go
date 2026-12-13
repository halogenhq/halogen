package schema

// RecordTitle is the key under which a record carries the title that its
// resource's RecordTitleFunc gives it, beside its attributes, for a resource
// whose title isn't one attribute. No model column can be named so.
const RecordTitle = "$title"
