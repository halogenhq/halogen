package panelsession

import (
	"maps"

	"go.laravel.com/date"
	"go.laravel.com/session"
	"go.laravel.com/web"
)

const (
	// The renderer sends its tab's name with each visit, and the browser again
	// with the page that a redirect leads to.
	tabHeader = "X-Halogen-Tab"

	// The tab whose write flashed what the session holds.
	flashedBy = "halogen.flashed_by"

	waitingAnswers = "halogen.waiting_answers"

	answerSeconds = 60
)

// Where the framework keeps Inertia's flash data and a validation's errors.
var answerKeys = []string{"inertia.flash_data", "errors"}

// What a write answered a tab whose page another tab's request came before.
type answer struct {
	Until   int64          `json:"until"`
	Flashed map[string]any `json:"flashed"`
}

// answerTab runs next with the answer that waits for the request's tab, and
// puts the one to another tab aside.
func answerTab(r *web.Request, next web.Next) *web.Response {
	s, tab := r.Session(), r.Header.Get(tabHeader)
	takeAnswer(s, tab, date.Now(r).Unix())
	response := next(r)
	// A browser that loads the next page whole names no tab, so what waits
	// there is for whoever asks next.
	if tab != "" && response.Header.Get("X-Inertia-Location") == "" {
		s.Put(flashedBy, tab)
	}

	return response
}

// ForgetAnswers drops the answers to the tabs of a user whose session another
// has.
func ForgetAnswers(s *session.Session) {
	s.Forget(waitingAnswers)
	if _, ok := s.Pull[string](flashedBy); ok {
		s.Forget(answerKeys...)
	}
}

func takeAnswer(s *session.Session, tab string, now int64) {
	waiting, _ := s.Pull[map[string]answer](waitingAnswers)
	maps.DeleteFunc(waiting, func(_ string, a answer) bool { return a.Until <= now })
	if other, ok := s.Pull[string](flashedBy); ok && other != tab {
		flashed := map[string]any{}
		for _, key := range answerKeys {
			if value, ok := s.Pull[any](key); ok {
				flashed[key] = value
			}
		}
		if len(flashed) > 0 {
			if waiting == nil {
				waiting = map[string]answer{}
			}
			waiting[other] = answer{now + answerSeconds, flashed}
		}
	}
	for key, value := range waiting[tab].Flashed {
		s.Now(key, value)
	}
	delete(waiting, tab)
	if len(waiting) > 0 {
		s.Put(waitingAnswers, waiting)
	}
}
