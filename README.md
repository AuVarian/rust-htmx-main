
watchexec -e rs -e html -e css -r cargo run
npx @tailwindcss/cli -i static/css/input.css -o static/css/output.css --minify --watch