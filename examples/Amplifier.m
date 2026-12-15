classdef Amplifier < matlab.apps.AppBase
    properties (Access = public)
        UIFigure matlab.ui.Figure
        Gain matlab.ui.control.Slider
        Input matlab.ui.control.NumericEditField
        Result matlab.ui.control.NumericEditField
        Calculate matlab.ui.control.Button
        Curve matlab.ui.control.UIAxes
    end
    methods (Access = private)
        function CalculatePushed(app, event)
            gain = app.Gain.Value;
            amplitude = app.Input.Value * gain;
            t = linspace(0, 2*pi, 101);
            app.Result.Value = amplitude;
            plot(app.Curve, t, amplitude*sin(t));
        end
        function createComponents(app)
            app.UIFigure = uifigure('Name','Amplifier');
            app.Gain = uislider(app.UIFigure);
            app.Gain.Position = [60 360 200 3];
            app.Gain.Limits = [0 10];
            app.Gain.Value = 3;
            app.Input = uieditfield(app.UIFigure,'numeric');
            app.Input.Position = [280 340 90 32];
            app.Input.Value = 2;
            app.Result = uieditfield(app.UIFigure,'numeric');
            app.Result.Position = [400 340 90 32];
            app.Result.Value = 0;
            app.Calculate = uibutton(app.UIFigure,'push');
            app.Calculate.Text = 'Calculer';
            app.Calculate.Position = [60 290 160 32];
            app.Calculate.ButtonPushedFcn = createCallbackFcn(app, @CalculatePushed, true);
            app.Curve = uiaxes(app.UIFigure);
            app.Curve.Position = [40 30 460 235];
        end
    end
    methods (Access = public)
        function app = Amplifier
            createComponents(app);
            registerApp(app,app.UIFigure);
        end
    end
end
