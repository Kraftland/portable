#!/usr/bin/bash

# Generate .po files for Dynamic Permissions

xgettext \
	lib/config/src/definitions/consent.rs \
	src/pref/permissions/consent/impls/ask/zenity.rs \
	src/bind/subsystems/user/expose/validator/file_exposure/question.rs \
	src/ipc/init/aux_start/version.rs \
	src/pref/runtime/cmdline/help.rs \
	--package-name="org.kraftland.portable" \
	--package-version="0.1.0" \
	--copyright-holder="Kraftland Organisation" \
	--language=Rust \
	--from-code=UTF-8 \
	--output=po/messages.pot

cat /usr/share/i18n/SUPPORTED | grep -iE '\.utf-?8[[:space:]]' | while read -r locale; do
	lang="${locale%%.*}"

	if [[ -f "po/${lang}.po" ]]; then
		msgmerge \
			--update \
			--backup=none \
			"po/${lang}.po" \
			po/messages.pot
	else
		msginit \
			--input=po/messages.pot \
			--locale="${lang}" \
			--output-file="po/${lang}.po" \
			--no-translator
	fi
done