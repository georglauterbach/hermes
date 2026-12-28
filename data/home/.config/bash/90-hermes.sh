#! /usr/bin/env bash

# ! USE ${HOME}/.config/bash/91-hermes_settings.sh
#   FOR ADJUSTING HOW HERMES SETS UP YOUR TERMINAL

[[ ${-} == *i* ]] || return 0

if [[ -v CURSOR_AGENT ]]; then
  export PS1='\u@\h \W $ '
  return 0
fi

function hermes::is_command() { command -v "${1:?}" &>/dev/null ; }
function hermes::__evaluates_to_true() { [[ -v ${1:?} ]] && [[ ${!1,,} == 'true' ]] ; }
function hermes::__call_and_unset() { "${1:?}" "${@:2}" ; unset "${1}" ; }

function hermes::__log() {
  declare -r level=${1:?log level required}
  shift 1
  printf '%s %5s hermes: %s\n' "$(date --iso-8601=s)" "${level^^}" "${*}"
}

function hermes::__setup_variables() {
  local segment
  PATH=${PATH:-'/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin'}

  # shellcheck disable=SC2066
  for segment in "${HOME}/.local/bin"; do
    [[ -d ${segment} ]] && [[ ${PATH} != *${segment}* ]] && PATH="${segment}:${PATH}"
  done

  # shellcheck disable=SC2066
  for segment in "${HOME}/.cargo/env"; do
    # shellcheck source=/dev/null
    [[ -s ${segment} ]] && [[ -r ${segment} ]] && source "${segment}"
  done

  XDG_CONFIG_HOME=${XDG_CONFIG_HOME:-${HOME}/.config}
  XDG_CACHE_HOME=${XDG_CACHE_HOME:-${HOME}/.cache}
  XDG_DATA_HOME=${XDG_DATA_HOME:-${HOME}/.local/share}
  XDG_STATE_HOME=${XDG_STATE_HOME:-${HOME}/.local/state}

  if [[ ! -v VISUAL ]]; then
    if   hermes::is_command fresh ; then VISUAL='fresh'
    elif hermes::is_command nvim  ; then VISUAL='nvim'
    elif hermes::is_command vim   ; then VISUAL='vim'
    elif hermes::is_command nano  ; then VISUAL='nano'
    else VISUAL=''
    fi
  fi

  EDITOR=${EDITOR:-${VISUAL}}
  hermes::is_command less && export PAGER=${PAGER:-$(command -v less)}

  if [[ ! -v LANG ]]; then
    # shellcheck source=/dev/null
    [[ -r /etc/locale.conf ]] && source /etc/locale.conf
    LANG=${LANG:-C.UTF-8}
  fi

  # We do not set `LC_ALL` because it overrides all other `LC_*` variables
  LANGUAGE=${LANGUAGE:-${LANG}}

  export PATH VISUAL EDITOR LANG LANGUAGE
  export XDG_CONFIG_HOME XDG_CACHE_HOME XDG_DATA_HOME XDG_STATE_HOME
}

function hermes::__setup_completion() {
  shopt -oq posix && return 0

  local path
  for path in "${XDG_CONFIG_HOME}/bash_completion" /usr/share/bash-completion/bash_completion; do
    # shellcheck source=/dev/null
    [[ -r ${path} ]] && source "${path}"
  done
}

function hermes::__setup_prompt() {
  if hermes::__evaluates_to_true HERMES_INIT_STARSHIP && hermes::is_command starship; then
    export STARSHIP_CONFIG=${STARSHIP_CONFIG:-${HOME}/.config/starship/starship.toml}
    # shellcheck source=/dev/null
    source <(starship init bash)

    # We disable PS0 and preexec hooks because they mess with trapping signals like SIGUSR2
    unset -f starship_preexec_ps0 2>/dev/null
    export PS0=''

    if hermes::__evaluates_to_true HERMES_INIT_FLYLINE; then
      # shellcheck disable=SC2329
      function hermes::__set_transient_prompt() {
        PS1_FINAL=$(starship module character --status="${STARSHIP_CMD_STATUS:-0}")
        if [[ ${PWD:=} != "${__HERMES__TRANSIENT_PROMPT_PWD:-}" ]]; then
          # shellcheck disable=SC2034
          PS1_FINAL="\$(starship module directory) ${PS1_FINAL}"
        fi
        __HERMES__TRANSIENT_PROMPT_PWD=${PWD}
      }
      # shellcheck disable=SC2034
      RPS1_FINAL='' starship_precmd_user_func=hermes::__set_transient_prompt
    fi
  else
    export PROMPT_DIRTRIM=4 PS2='' PS4='> '
  fi

  if hermes::__evaluates_to_true HERMES_INIT_FLYLINE && [[ -s ${HOME}/.local/lib/libflyline.so ]]; then
    command -v flyline &>/dev/null || enable -f "${HOME}/.local/lib/libflyline.so" flyline

    flyline --set-newline-marker ''
    flyline editor --auto-close-chars false
    flyline editor --show-inline-history true
    flyline history --backend flyline --jsonl-path "${XDG_CACHE_HOME}/bash_history.jsonl"
    flyline mouse --mode disabled
    flyline set-style selected-text=reverse

    flyline suggestions --sort-order alphabetical
    flyline suggestions flycomp --enabled false
    flyline suggestions set-fuzzy-mode none

    flyline key --clear-defaults
    flyline key bind AnyChar          always=insertChar
    flyline key bind Shift+AnyChar    always=insertChar

    flyline key bind Down             always=nextHistoryEntry
    flyline key bind Down             !cursorOnFinalLine=moveLineDown
    flyline key bind Shift+Down       always=moveLineDownExtendSelection

    flyline key bind Right            always=moveRight
    flyline key bind Shift+Right      always=moveRightExtendSelection
    flyline key bind Ctrl+Right       always=moveRightOneWordPart
    flyline key bind Ctrl+Shift+Right always=moveRightOneWordPartExtendSelection
    flyline key bind Alt+Right        always=moveRightOneWord
    flyline key bind Alt+Shift+Right  always=moveRightOneWordExtendSelection
    flyline key bind Right \
      inlineSuggestionAvailable+cursorAtEnd+!tabCompletionMultiColAvailable=inlineSuggestionAccept
    flyline key bind Right \
      tabCompletionPreviewAvailable+cursorAtEnd+!tabCompletionMultiColAvailable=tabCompletionAcceptEntry

    flyline key bind Up               always=prevHistoryEntry
    flyline key bind Up               !cursorOnFirstLine=moveLineUp
    flyline key bind Shift+Up         always=moveLineUpExtendSelection

    flyline key bind Left             always=moveLeft
    flyline key bind Shift+Left       always=moveLeftExtendSelection
    flyline key bind Ctrl+Left        always=moveLeftOneWordPart
    flyline key bind Ctrl+Shift+Left  always=moveLeftOneWordPartExtendSelection
    flyline key bind Alt+Left         always=moveLeftOneWord
    flyline key bind Alt+Shift+Left   always=moveLeftOneWordExtendSelection

    flyline key bind Home             always=moveLeftStartOfLine
    flyline key bind End              always=moveRightEndOfLine

    flyline key bind Backspace        always=deleteLeft
    flyline key bind Ctrl+Backspace   always=deleteLeftOneWordPart
    flyline key bind Alt+Backspace    always=deleteLeftOneWord

    flyline key bind Delete           always=deleteRight
    flyline key bind Ctrl+Delete      always=deleteRightOneWordPart
    flyline key bind Alt+Delete       always=deleteRightOneWord

    flyline key bind Ctrl+l           always=clearScreen
    flyline key bind Ctrl+d           bufferIsEmpty=exit
    flyline key bind Ctrl+c           always=cancel
    flyline key bind Ctrl+c           textSelected=copyTarget
    flyline key bind Ctrl+v           always=pasteSystemClipboard

    flyline key bind Esc              always=toggleMouse
    flyline key bind Esc              textSelected=escapeToNormalMode
    flyline key bind Esc              tabCompletionWaiting=escapeToNormalMode
    flyline key bind Esc              tabCompletion=escapeToNormalMode
    flyline key bind Esc              tabCompletionAvailable=escapeToNormalMode

    flyline key bind Tab              always=runTabCompletion
    flyline key bind Tab              tabCompletionAvailable=tabCompletionNextSuggestion
    flyline key bind Tab              tabCompletionOneResult=tabCompletionAcceptEntry
    flyline key bind Shift+Tab        tabCompletionAvailable=tabCompletionPrevSuggestion
    flyline key bind Shift+BackTab    tabCompletionAvailable=tabCompletionPrevSuggestion

    flyline key bind Enter            always=submitOrNewline
    flyline key bind Enter            multilineBuffer=insertNewline
    flyline key bind Enter            multilineBuffer+cursorAtEndTrimmed=submitOrNewline
    flyline key bind Enter            tabCompletionEntrySelected=tabCompletionAcceptEntry
  fi
}

function hermes::__setup_history() {
  if hermes::__evaluates_to_true HERMES_INIT_STINKPOT && hermes::is_command stinkpot; then
    export HISTFILE=${HISTFILE:-/dev/null} HISTCONTROL=${HISTCONTROL:-ignoreboth}
    # shellcheck source=/dev/null
    source <(stinkpot init bash)
    hermes::is_command flyline && flyline key bind Ctrl+r 'always=runBashCommand(__stinkpot_search)'
  else
    HISTFILE=${HISTFILE:-${XDG_CACHE_HOME}/bash/history.txt}
    HISTCONTROL=${HISTCONTROL:-ignoreboth}
    HISTSIZE=${HISTSIZE:-10000}
    HISTFILESIZE=${HISTFILESIZE:-10000}
    shopt -s histappend
    mkdir -p "${HISTFILE%/*}" &>/dev/null || :
    export HISTFILE HISTCONTROL HISTSIZE HISTFILESIZE
  fi
}

function hermes::__setup_programs() {
  if hermes::__evaluates_to_true HERMES_INIT_BAT && hermes::is_command bat; then
    export BAT_STYLE=plain
    if [[ -v PAGER ]]; then
      export MANPAGER="sh -c 'sed -u -e \"s/\\x1B\[[0-9;]*m//g; s/.\\x08//g\" | bat -p -l man'"
      export MANROFFOPT='-c'
    fi
  fi

  if hermes::__evaluates_to_true HERMES_INIT_FZF && hermes::is_command fzf; then
    # shellcheck source=/dev/null
    source <(fzf --bash)
  fi
  if hermes::__evaluates_to_true HERMES_INIT_ZOXIDE && hermes::is_command zoxide; then
    # shellcheck source=/dev/null
    source <(zoxide init bash)
  fi
}

function hermes::__setup_overrides() {
  # The checks on `[[ -t 0 ]]` guard against missing stdin, which
  # is a problem in agent sessions because it leads to hanging. Overrides
  # with a different output format also check `[[ -t 1 ]]`, so that pipes
  # and redirects receive the output of the original command.

  if hermes::__evaluates_to_true HERMES_OVERRIDE_CAT_WITH_BAT && hermes::is_command bat; then
    # shellcheck disable=SC2329
    function cat() {
      if [[ -t 0 ]]; then command bat --paging=never "${@}"; else command cat "${@}"; fi
    }
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_CD_WITH_ZOXIDE && hermes::is_command zoxide; then
    alias cd='z'
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_DIFF_WITH_DELTA && hermes::is_command delta; then
    # shellcheck disable=SC2329
    function diff() {
      if [[ -t 0 && -t 1 ]]; then command delta "${@}"; else command diff "${@}"; fi
    }
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_LESS_WITH_BAT && hermes::is_command bat; then
    # shellcheck disable=SC2329
    function less() {
      if [[ -t 0 ]]; then command bat --paging=always "${@}"; else command less "${@}"; fi
    }
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_LS_WITH_EZA && hermes::is_command eza; then
    # shellcheck disable=SC2329
    function ls() {
      if [[ -t 0 && -t 1 ]]; then
        command eza --long --binary --group --classify --extended --group-directories-first "${@}"
      else
        command ls "${@}"
      fi
    }
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_Y_WITH_YAZI && hermes::is_command yazi; then
    # shellcheck disable=SC2329
    function y() {
      local tmp_file dir
      tmp_file="$(mktemp -t ".yazi_dir_XXXXXX")"

      yazi "${@}" --cwd-file="${tmp_file}"
      dir="$(<"${tmp_file}")"

      if [[ -n ${dir} ]] && [[ ${dir} != "${PWD}" ]]; then
        builtin cd -- "${dir}" || { rm --force -- "${tmp_file}" ; return 1 ; }
      fi
      rm --force -- "${tmp_file}"
    }
  fi
}

function hermes::__setup_aliases() {
  alias gcs='git commit --signoff --gpg-sign'
  alias gf='git fetch --prune --tags --force'

  alias lsa='ls -A'
  alias ...='cd ../..'
  alias ....='cd ../../..'
  alias .....='cd ../../../..'
  alias ......='cd ../../../../..'
  alias .......='cd ../../../../../..'
}

function hermes::__setup_signal_handlers() {
  __HERMES__SHELLS_TO_UPDATE=${XDG_RUNTIME_DIR:-/tmp}/hermes-${UID}/shells
  __HERMES__SIGNAL_HANDLERS_SIGUSR2=()

  local state_directory=${__HERMES__SHELLS_TO_UPDATE%/*}
  # shellcheck disable=SC2174
  mkdir -p -m 700 "${state_directory}"

  # In `/tmp`, another user could have created the directory before us
  if [[ ! -O ${state_directory} || -L ${state_directory} ]]; then
    hermes::__log warn "'${state_directory}' belongs to another user - not registering for theme updates" >&2
    return 1
  fi

  # To perform cleanup of the current shell's PID, we run a dedicated script
  # when we receive the 'EXIT' signal. Not doing this is not an issue because
  # the `theme` script (https://github.com/georglauterbach/desktop) will also
  # clean up - having this handler is simply an optimization.
  # shellcheck disable=SC2329
  function hermes::__signal_handler_exit() {
    [[ -r ${__HERMES__SHELLS_TO_UPDATE} ]] || return 0

    # We overwrite the file in place, because other shells may already wait for
    # the lock on it; if we replaced the file, they would register in the old one.
    # We ignore SC2094 because we fully read the file first and overwrite it
    # only afterward.
    # shellcheck disable=SC2094
    {
      flock -x -w 2 3 || return 0
      local pids
      pids=$(grep -vxF -- "${$}" <&3 || :)
      printf '%s' "${pids:+${pids}$'\n'}" >"${__HERMES__SHELLS_TO_UPDATE}"
    } 3< "${__HERMES__SHELLS_TO_UPDATE}"
  }

  trap hermes::switch_theme SIGUSR2
  trap hermes::__signal_handler_exit EXIT

  { flock -x -w 2 3 ; echo "${$}" >&3 ; } 3>>"${__HERMES__SHELLS_TO_UPDATE}"
}

function hermes::__setup_theme() {
  if hermes::__evaluates_to_true HERMES_OVERRIDE_COLORS_BAT && hermes::is_command bat; then
    export BAT_THEME_DARK=evergruv-dark
    export BAT_THEME_LIGHT=evergruv-light
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_COLORS_BTOP && hermes::is_command btop; then
    # shellcheck disable=SC2329
    function hermes::__set_theme_btop() {
      local config_file=${XDG_CONFIG_HOME}/btop/btop.conf
      config_file=$(realpath --logical "${config_file}")
      if [[ -s ${config_file} ]]; then
        sed --in-place --regexp-extended \
          "s/^(color_theme =).*/\1 \"evergruv-${HERMES_THEME_VARIANT:?}\"/" \
          "${config_file}"
      fi
    }
    __HERMES__SIGNAL_HANDLERS_SIGUSR2+=(hermes::__set_theme_btop)
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_COLORS_DELTA && hermes::is_command delta; then
    # shellcheck disable=SC2329
    function hermes::__set_theme_delta() {
      local config_file=${XDG_CONFIG_HOME}/delta/delta.gitconfig
      config_file=$(realpath --logical "${config_file}")
      if [[ -s ${config_file} ]]; then
        sed --in-place --regexp-extended \
          "s/^(    features =) .*/\1 evergruv-${HERMES_THEME_VARIANT:?}/" \
          "${config_file}"
      fi
    }
    __HERMES__SIGNAL_HANDLERS_SIGUSR2+=(hermes::__set_theme_delta)
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_COLORS_EZA && hermes::is_command eza; then
    # shellcheck disable=SC2329
    function hermes::__set_theme_eza() {
      local config_dir=${XDG_CONFIG_HOME}/eza
      local theme_file=themes/${HERMES_THEME_VARIANT:?}.yaml
      if [[ -s ${config_dir}/${theme_file} ]]; then
        ln --symbolic --force "${theme_file}" "${config_dir}/theme.yaml"
      fi
    }
    __HERMES__SIGNAL_HANDLERS_SIGUSR2+=(hermes::__set_theme_eza)
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_COLORS_FLYLINE \
  && [[ -s ${HOME}/.local/lib/libflyline.so ]]; then
    # shellcheck source=/dev/null
    source <(dircolors --bourne-shell || :) # LS_COLORS for coloring completions

    __HERMES__FLYLINE_BASE_COLORS=(
      recognised-command='green'
      unrecognised-command='bold red'
      single-quoted-text='yellow'
      double-quoted-text='yellow'
      inline-suggestion='cyan'
      key-sequence-style='bold cyan'
      opening-and-closing-pair='magenta'
      rainbow-bracket1='yellow'
      rainbow-bracket2='green'
      rainbow-bracket3='cyan'
      rainbow-bracket4='blue'
      matching-char='green'
      selected-text='blue'
    )

    function hermes::__set_theme_flyline() {
      hermes::is_command flyline || return 0
      if [[ ${HERMES_THEME_VARIANT:?} == light ]]; then
        flyline set-style --default-theme "${HERMES_THEME_VARIANT}" \
          "${__HERMES__FLYLINE_BASE_COLORS[@]}" normal-text=black secondary-text=
        flyline set-cursor --backend flyline --effect fade --style "${__HERMES__COLOR_GREEN}"
      elif [[ ${HERMES_THEME_VARIANT} == dark ]]; then
        flyline set-style --default-theme "${HERMES_THEME_VARIANT}" \
          "${__HERMES__FLYLINE_BASE_COLORS[@]}" normal-text= secondary-text=white
        flyline set-cursor --backend flyline --effect fade --style "${__HERMES__COLOR_YELLOW}"
      fi
    }
    __HERMES__SIGNAL_HANDLERS_SIGUSR2+=(hermes::__set_theme_flyline)
    hermes::__set_theme_flyline
  fi

  if hermes::__evaluates_to_true HERMES_OVERRIDE_COLORS_FZF && hermes::is_command fzf; then
    [[ -v __HERMES__FZF_DEFAULT_OPTS ]] || __HERMES__FZF_DEFAULT_OPTS=${FZF_DEFAULT_OPTS:-}

    function hermes::__set_theme_fzf() {
      export FZF_DEFAULT_OPTS="--color=${HERMES_THEME_VARIANT} --color=fg:${__HERMES__COLOR_FOREGROUND},bg:${__HERMES__COLOR_BACKGROUND},hl:${__HERMES__COLOR_GREEN} --color=info:${__HERMES__COLOR_YELLOW},prompt:${__HERMES__COLOR_GREEN},pointer:${__HERMES__COLOR_BLUE} --color=marker:${__HERMES__COLOR_GREEN},spinner:${__HERMES__COLOR_CYAN},header:${__HERMES__COLOR_GREEN}"

      if [[ ${HERMES_THEME_VARIANT:?} == light ]]; then
        FZF_DEFAULT_OPTS+=" --color=fg+:${__HERMES__COLOR_FOREGROUND},bg+:${__HERMES__COLOR_BRIGHT_WHITE},hl+:${__HERMES__COLOR_GREEN}"
        FZF_DEFAULT_OPTS+=" --color=border:${__HERMES__COLOR_BORDER},gutter:${__HERMES__COLOR_BACKGROUND},query:${__HERMES__COLOR_FOREGROUND}"
        FZF_DEFAULT_OPTS+=" --color=scrollbar:${__HERMES__COLOR_GREEN},separator:${__HERMES__COLOR_BORDER}"
      elif [[ ${HERMES_THEME_VARIANT} == dark ]]; then
        FZF_DEFAULT_OPTS+=" --color=fg+:${__HERMES__COLOR_FOREGROUND},bg+:${__HERMES__COLOR_BLACK},hl+:${__HERMES__COLOR_GREEN}"
        FZF_DEFAULT_OPTS+=" --color=border:${__HERMES__COLOR_BORDER},gutter:${__HERMES__COLOR_BACKGROUND},query:${__HERMES__COLOR_FOREGROUND}"
        FZF_DEFAULT_OPTS+=" --color=scrollbar:${__HERMES__COLOR_GREEN},separator:${__HERMES__COLOR_BORDER}"
      fi
      FZF_DEFAULT_OPTS+=${__HERMES__FZF_DEFAULT_OPTS+ ${__HERMES__FZF_DEFAULT_OPTS}}
    }
    __HERMES__SIGNAL_HANDLERS_SIGUSR2+=(hermes::__set_theme_fzf)
    hermes::__set_theme_fzf
  fi
}

function hermes::__export_colors() {
  function get_theme_variant() {
    [[ ${1:-} =~ ^d(ark)?$  ]] && { theme_variant=dark  ; return ; }
    [[ ${1:-} =~ ^l(ight)?$ ]] && { theme_variant=light ; return ; }

    if hermes::is_command gsettings && ! hermes::__evaluates_to_true HERMES_THEME_SKIP_GSETTINGS; then
      local gsettings_variant
      gsettings_variant=$(gsettings get org.gnome.desktop.interface color-scheme |& tr -d "'" || :)
      if [[ ${gsettings_variant} == prefer-light ]]; then
        theme_variant=light
      elif [[ ${gsettings_variant} == prefer-dark ]]; then
        theme_variant=dark
      fi
      return
    fi

    if [[ ${COLORFGBG:-} =~ \;([0-9]+)$ ]]; then
      if (( BASH_REMATCH[1] > 6 )) && (( BASH_REMATCH[1] != 8 )); then
        theme_variant=light
      else
        theme_variant=dark
      fi
      return
    fi

    [[ ${TERM:-dumb} == dumb ]] && return
    [[ ! -r /dev/tty || ! -w /dev/tty ]] && return

    read -r -t 0 < /dev/tty && return

    local saved color buffer osc da1 rest red green blue perceived_luminance
    local osc_prefix=$'\e]11;'
    local da1_pattern=$'\e\[[0-9;?]*c'
    saved=$(stty -g < /dev/tty) || return
    trap 'stty "${saved}" < /dev/tty 2>/dev/null; trap - RETURN INT TERM' RETURN INT TERM

    # keep ISIG (Ctrl-C); time 3 = 300 ms per byte
    stty -echo -icanon min 0 time 3 < /dev/tty || return
    printf '%s' $'\e]11;?\e\\\e[c' >/dev/tty || return

    local deadline=$((SECONDS + 2))
    while (( SECONDS < deadline )); do
      if IFS= read -r -n 1 -d '' color < /dev/tty; then
        buffer+=${color}
        [[ ${buffer} =~ ${da1_pattern} ]] && break
      fi
    done

    rest=${buffer}
    if [[ ${buffer} == *"${osc_prefix}"* ]]; then
      local before_osc=${buffer%%"${osc_prefix}"*}
      local osc_tail=${buffer#*"${osc_prefix}"}
      local osc_body
      local osc_terminator
      if [[ ${osc_tail} == *$'\a'* ]]; then
        osc_body=${osc_tail%%$'\a'*}
        osc_terminator=$'\a'
      elif [[ ${osc_tail} == *$'\e\\'* ]]; then
        osc_body=${osc_tail%%$'\e\\'*}
        osc_terminator=$'\e\\'
      else
        rest=${before_osc}
        osc_tail=
      fi
      if [[ -n ${osc_tail} ]]; then
        osc=${osc_prefix}${osc_body}${osc_terminator}
        rest=${buffer/"${osc}"/}
      fi
    fi

    if [[ ${rest} =~ ${da1_pattern} ]]; then
      da1=${BASH_REMATCH[0]}
      rest=${rest/"${da1}"/}
    elif [[ ${rest} == *$'\e['* ]]; then
      rest=${rest%%$'\e['*}
    fi

    __HERMES__TYPEAHEAD=${rest}

    if [[ ${osc} =~ rgb:([0-9a-fA-F]+)/([0-9a-fA-F]+)/([0-9a-fA-F]+) ]]; then
      red=${BASH_REMATCH[1]}
      green=${BASH_REMATCH[2]}
      blue=${BASH_REMATCH[3]}
      (( ${#red} == 1 )) && red=${red}${red}
      (( ${#green} == 1 )) && green=${green}${green}
      (( ${#blue} == 1 )) && blue=${blue}${blue}
      red=$((16#${red:0:2}))
      green=$((16#${green:0:2}))
      blue=$((16#${blue:0:2}))
      perceived_luminance=$(( (red * 299 + green * 587 + blue * 114) / 1000 ))
      if (( perceived_luminance > 128 )); then theme_variant=light; else theme_variant=dark; fi
      return
    fi
  }

  local theme_variant=${HERMES_THEME_VARIANT_FALLBACK:=dark}
  __HERMES__TYPEAHEAD=
  get_theme_variant "${@}"

  # ! The color values set in this function are kept in sync with
  #   https://github.com/georglauterbach/desktop/tree/main/data/home/.config/alacritty/themes
  #   (except for the border color, which comes from
  #   https://github.com/georglauterbach/evergruv/blob/main/theme.yaml)
  if [[ ${theme_variant} == light ]]; then
    HERMES_THEME_VARIANT=light
    __HERMES__COLOR_BACKGROUND='#F5F5F2'
    __HERMES__COLOR_FOREGROUND='#505D65'
    __HERMES__COLOR_BLACK='#363E42'
    __HERMES__COLOR_RED='#F85552'
    __HERMES__COLOR_GREEN='#8DA101'
    __HERMES__COLOR_YELLOW='#D69A00'
    __HERMES__COLOR_BLUE='#3A94C5'
    __HERMES__COLOR_MAGENTA='#DF69BA'
    __HERMES__COLOR_CYAN='#35A77C'
    __HERMES__COLOR_WHITE='#999997'
    __HERMES__COLOR_BRIGHT_BLACK='#7E919C'
    __HERMES__COLOR_BRIGHT_WHITE='#EBEBE4'
    __HERMES__COLOR_BORDER='#D5D6D6'
  elif [[ ${theme_variant} == dark ]]; then
    HERMES_THEME_VARIANT=dark
    __HERMES__COLOR_BACKGROUND='#1D2021'
    __HERMES__COLOR_FOREGROUND='#DDC7A1'
    __HERMES__COLOR_BLACK='#141617'
    __HERMES__COLOR_RED='#EA6962'
    __HERMES__COLOR_GREEN='#A9B665'
    __HERMES__COLOR_YELLOW='#D8A657'
    __HERMES__COLOR_BLUE='#7DAEA3'
    __HERMES__COLOR_MAGENTA='#D3869B'
    __HERMES__COLOR_CYAN='#89B482'
    __HERMES__COLOR_WHITE='#A39377'
    __HERMES__COLOR_BRIGHT_BLACK='#2B2A29'
    __HERMES__COLOR_BRIGHT_WHITE='#FFE6BA'
    __HERMES__COLOR_BORDER='#2E2D29'
  else
    hermes::__log error "(bug) theme variant '${theme_variant}' unknown - must be 'dark' or 'light'" >&2
    return 1
  fi
}

# Trigger a theme switch for TUI applications
#
# Certain applications (e.g., btop, delta, etc.) have no (working) automation for
# triggering theme variant switches. Hence, you can either call this function manually
# or, when hermes is used in conjunction with <https://github.com/georglauterbach/desktop>,
# have it called when SIGUSR2 is received.
function hermes::switch_theme() {
  hermes::__export_colors "${@}"

  local __function
  for __function in "${__HERMES__SIGNAL_HANDLERS_SIGUSR2[@]}"; do
    "${__function}"
  done
}

# Show information related to the current setup of hermes
function hermes::debug() {
  local __name
  for __name in ${!HERMES_*} ${!__HERMES__*}; do
    declare -n __VAL=${__name}
    echo "${__name}=\"${__VAL[*]}\""
    unset __VAL
  done
}

# Download the latest version of hermes
function hermes::download_latest_version() {
  local location=${HOME}/.local/bin/hermes
  local uri_base=https://github.com/georglauterbach/hermes/releases
  local version

  version=$(curl --silent --show-error --fail --location \
    --write-out '%{url_effective}' --output /dev/null \
    "${uri_base}/latest") || return 1
  version=${version##*/}

  mkdir --parents "${location%/*}"
  if ! curl --silent --show-error --fail --location --output "${location}.new" \
    "${uri_base}/download/${version}/hermes-${version}-$(uname -m)-unknown-linux-musl"; then
    rm --force "${location}.new"
    return 1
  fi

  chmod +x "${location}.new"
  mv --force "${location}.new" "${location}"
}

function hermes::__main() {
  if [[ -r ${HOME}/.config/bash/91-hermes_settings.sh ]]; then
    # shellcheck source=91-hermes_settings.sh
    source "${HOME}/.config/bash/91-hermes_settings.sh"
  fi

  shopt -s checkwinsize globstar autocd

  local setup_function=(variables completion prompt history programs overrides)

  if hermes::__evaluates_to_true HERMES_ENABLE_ADDITIONAL_ALIASES; then
    setup_function+=(aliases)
  else
    unset hermes::__setup_aliases
  fi

  if hermes::__evaluates_to_true HERMES_THEME_ENABLE; then
    hermes::__export_colors
    setup_function+=(signal_handlers theme)
  else
    unset hermes::{switch_theme,__{export_colors,setup_{signal_handlers,theme}}}
  fi

  local __function
  for __function in "${setup_function[@]}"; do
    hermes::__call_and_unset "hermes::__setup_${__function}" || :
  done

  if [[ -n ${__HERMES__TYPEAHEAD:-} ]]; then
    # We put typed lines into the history instead of executing them, because
    # they are read from the terminal and might not (only) stem from the user.
    local __typeahead=${__HERMES__TYPEAHEAD}
    local __line
    unset __HERMES__TYPEAHEAD

    printf '%s' "${__typeahead}"
    [[ ${__typeahead: -1} == $'\n' ]] || printf '\n'
    while [[ ${__typeahead} == *$'\n'* ]]; do
      __line=${__typeahead%%$'\n'*}
      __typeahead=${__typeahead#*$'\n'}
      [[ -n ${__line} ]] && builtin history -s "${__line}"
    done
    [[ -z ${__typeahead} ]] || builtin history -s "${__typeahead}"
  fi

  if hermes::__evaluates_to_true HERMES_ENABLE_EXPORT_OF_ENVS; then
    # shellcheck disable=SC2086
    export ${!HERMES_*} ${!__HERMES__*}
  fi
}

hermes::__call_and_unset hermes::__main "${@}"
